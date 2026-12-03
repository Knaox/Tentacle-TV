//! L'ENVOL de l'image sous Linux (Wayland) — règles pures. macOS et Windows déplacent la FENÊTRE
//! PiP de l'image du lecteur à son coin (`video/pip_motion.rs`) ; une superposition `layer-shell`
//! ne se déplace pas : c'est l'IMAGE (la sous-surface vidéo, enfant de la fenêtre PiP, qui peut en
//! déborder) qui vole de la place du lecteur à son cadre, puis en revient. Un client Wayland
//! ignore où est sa fenêtre à l'écran — sauf quand elle le remplit : AGRANDIE, son coin bas est
//! celui de la zone où le compositeur range aussi la superposition ; en PLEIN ÉCRAN, elle est
//! l'écran. Là, l'image part de sa vraie place. Fenêtre flottante : on ne le sait pas, et on ne
//! l'invente pas — l'image se pose dans son coin en rétrécissant (`arrival`), sans prétendre
//! venir d'un endroit précis.

use super::geometry::picture_in;
use super::rules::Box2;

/// L'image arrive (ou repart) à cette échelle quand la place du lecteur n'est pas connue.
const ARRIVAL_SCALE: f64 = 1.4;

/// Ce que la fenêtre de l'application dit de sa place à l'écran.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HomeState {
    /// Quelque part sur l'écran : sa place n'est pas connue.
    #[default]
    Floating,
    /// Elle remplit la zone de travail (l'écran moins les tableaux de bord).
    Maximized,
    /// Elle est l'écran.
    Fullscreen,
}

/// La fenêtre de l'application, vue par la scène au moment du geste.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Home {
    pub state: HomeState,
    /// La taille de sa surface, en points.
    pub size: (f64, f64),
    /// Le cadre du lecteur dans cette fenêtre (là où la vidéo se montre, bandes noires comprises).
    pub slot: Box2,
    /// Son échelle : celle de l'écran où la fenêtre PiP s'ouvre.
    pub scale: f64,
}

impl Home {
    /// La taille en pixels de la vidéo dans le lecteur (`None` : la scène ne l'a pas dite).
    pub fn pixels(&self) -> Option<(u32, u32)> {
        let px = |v: f64| ((v * self.scale).round() as u32).max(2);
        (self.slot.width >= 1.0 && self.slot.height >= 1.0).then(|| (px(self.slot.width), px(self.slot.height)))
    }

    /// Le ratio du tampon de mpv dans le lecteur (celui de son cadre) ; `aspect` sans cadre connu.
    pub fn buffer_aspect(&self, aspect: f64) -> f64 {
        match self.pixels() {
            Some(_) => self.slot.width / self.slot.height,
            None => aspect,
        }
    }
}

/// La fenêtre PiP : sa taille (points), le coin qui la tient, sa marge au bord, et son écran.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perch {
    pub size: (f64, f64),
    pub right: bool,
    pub bottom: bool,
    pub margin: f64,
    pub screen: (f64, f64),
}

/// L'image du lecteur (sans ses bandes noires), dans le repère de la fenêtre PiP — `None` : la
/// place de la fenêtre de l'application n'est pas connue. Agrandie : exact pour un coin du BAS
/// (le bas de la fenêtre est celui de la zone de travail ; en haut, sa barre de titre, dessinée
/// par le système, décale d'une hauteur qu'on ignore). Plein écran : à l'épaisseur d'un tableau
/// de bord près (la superposition l'évite, la fenêtre non).
pub fn player_picture(home: &Home, aspect: f64, perch: &Perch) -> Option<Box2> {
    let (w, h) = perch.size;
    // L'origine de la fenêtre PiP dans le repère de la fenêtre de l'application.
    let origin = match home.state {
        HomeState::Floating => return None,
        HomeState::Maximized if !perch.bottom => return None,
        HomeState::Maximized => (
            if perch.right {
                home.size.0 - perch.margin - w
            } else {
                perch.margin
            },
            home.size.1 - perch.margin - h,
        ),
        HomeState::Fullscreen => (
            if perch.right {
                perch.screen.0 - perch.margin - w
            } else {
                perch.margin
            },
            if perch.bottom {
                perch.screen.1 - perch.margin - h
            } else {
                perch.margin
            },
        ),
    };
    if home.slot.width < 1.0 || home.slot.height < 1.0 {
        return None;
    }
    let picture = picture_in(&home.slot, aspect);
    Some(Box2 {
        x: picture.x - origin.0,
        y: picture.y - origin.1,
        ..picture
    })
}

/// Place inconnue : l'image, plus grande, appuyée sur le coin tenu — elle se pose en rétrécissant
/// (et repart en grandissant), sans quitter son coin.
pub fn arrival(slot: &Box2, right: bool, bottom: bool) -> Box2 {
    let (width, height) = (slot.width * ARRIVAL_SCALE, slot.height * ARRIVAL_SCALE);
    Box2 {
        x: if right { slot.x + slot.width - width } else { slot.x },
        y: if bottom { slot.y + slot.height - height } else { slot.y },
        width,
        height,
    }
}

/// D'où l'image part (et où elle revient) : sa vraie place quand on la connaît, sinon `arrival`.
pub fn far_end(home: &Home, aspect: f64, perch: &Perch, slot: &Box2) -> Box2 {
    player_picture(home, aspect, perch).unwrap_or_else(|| arrival(slot, perch.right, perch.bottom))
}

/// Le cadre qu'un tampon AVEC ses bandes noires (au ratio `buffer_aspect`, l'image au ratio
/// `aspect` centrée dedans) doit occuper pour que son image tombe exactement sur `picture` : tant
/// que mpv n'a pas encore rendu à sa nouvelle taille, c'est ce tampon-là qui vole.
pub fn with_bars(picture: &Box2, aspect: f64, buffer_aspect: f64) -> Box2 {
    if !(aspect.is_finite() && buffer_aspect.is_finite() && aspect > 0.0 && buffer_aspect > 0.0) {
        return *picture;
    }
    let (width, height) = if buffer_aspect < aspect {
        // Tampon plus haut que l'image : bandes en haut et en bas.
        (picture.width, picture.width / buffer_aspect)
    } else {
        (picture.height * buffer_aspect, picture.height)
    };
    Box2 {
        x: picture.x - (width - picture.width) / 2.0,
        y: picture.y - (height - picture.height) / 2.0,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: (f64, f64) = (1920.0, 1080.0);

    fn perch(right: bool, bottom: bool) -> Perch {
        Perch {
            size: (516.0, 306.0),
            right,
            bottom,
            margin: 20.0,
            screen: SCREEN,
        }
    }

    fn home(state: HomeState, size: (f64, f64)) -> Home {
        Home {
            state,
            size,
            slot: Box2 {
                x: 0.0,
                y: 0.0,
                width: size.0,
                height: size.1,
            },
            scale: 2.0,
        }
    }

    #[test]
    fn a_floating_window_says_nothing_of_its_place() {
        let home = home(HomeState::Floating, (1440.0, 900.0));
        assert_eq!(player_picture(&home, 16.0 / 9.0, &perch(true, true)), None);
    }

    #[test]
    fn maximized_the_picture_is_placed_from_the_shared_bottom_corner() {
        // Fenêtre agrandie de 1920 × 1036 (un tableau de bord de 44 points quelque part) : son bas
        // droit est celui de la zone où la superposition est rangée, à la marge.
        let home = home(HomeState::Maximized, (1920.0, 1036.0));
        let seen = player_picture(&home, 16.0 / 9.0, &perch(true, true)).unwrap();
        // L'image 16:9 dans 1920 × 1036 : 1841,8 × 1036, centrée.
        assert!((seen.height - 1036.0).abs() < 1e-9);
        // Le bas de l'image est à `marge` SOUS le bas de la fenêtre PiP (hauteur 306).
        assert!((seen.y + seen.height - (306.0 + 20.0)).abs() < 1e-9);
        // Son bord droit : à (marge + bande noire) à droite du bord droit de la fenêtre PiP.
        let band = (1920.0 - seen.width) / 2.0;
        assert!((seen.x + seen.width - (516.0 + 20.0 - band)).abs() < 1e-9);
        // Coin bas-gauche : même règle, de l'autre côté.
        let left = player_picture(&home, 16.0 / 9.0, &perch(false, true)).unwrap();
        assert!((left.x - (band - 20.0)).abs() < 1e-9);
        // Coin du haut : la barre de titre du système décale d'une hauteur inconnue.
        assert_eq!(player_picture(&home, 16.0 / 9.0, &perch(true, false)), None);
    }

    #[test]
    fn fullscreen_the_window_is_the_screen() {
        let home = home(HomeState::Fullscreen, SCREEN);
        let seen = player_picture(&home, 16.0 / 9.0, &perch(true, true)).unwrap();
        assert_eq!((seen.width, seen.height), SCREEN);
        // La fenêtre PiP est à (1384, 754) de l'écran : l'écran est à l'opposé dans son repère.
        assert_eq!((seen.x, seen.y), (-1384.0, -754.0));
        let top_left = player_picture(&home, 16.0 / 9.0, &perch(false, false)).unwrap();
        assert_eq!((top_left.x, top_left.y), (-20.0, -20.0));
    }

    #[test]
    fn unknown_the_picture_lands_from_its_own_corner() {
        let slot = Box2 {
            x: 18.0,
            y: 18.0,
            width: 480.0,
            height: 270.0,
        };
        let far = arrival(&slot, true, true);
        // Plus grande, même coin bas-droit : elle rétrécit sur place.
        assert!(far.width > slot.width && (far.width / far.height - 16.0 / 9.0).abs() < 1e-9);
        assert!((far.x + far.width - (slot.x + slot.width)).abs() < 1e-9);
        assert!((far.y + far.height - (slot.y + slot.height)).abs() < 1e-9);
        let far = arrival(&slot, false, false);
        assert_eq!((far.x, far.y), (slot.x, slot.y));
        // `far_end` : connue, la vraie place ; inconnue, l'arrivée sur place.
        let floating = home(HomeState::Floating, (1440.0, 900.0));
        assert_eq!(
            far_end(&floating, 16.0 / 9.0, &perch(true, true), &slot),
            arrival(&slot, true, true)
        );
    }

    #[test]
    fn a_buffer_with_bars_keeps_its_picture_on_the_flight_path() {
        let picture = Box2 {
            x: 100.0,
            y: 50.0,
            width: 478.0,
            height: 200.0,
        };
        // Un film 2,39:1 rendu dans un tampon 16:9 : bandes en haut et en bas.
        let shown = with_bars(&picture, 2.39, 16.0 / 9.0);
        assert_eq!((shown.x, shown.width), (100.0, 478.0));
        assert!((shown.height - 478.0 * 9.0 / 16.0).abs() < 1e-9);
        assert!((shown.y + shown.height / 2.0 - 150.0).abs() < 1e-9);
        // L'image du tampon retombe sur `picture`.
        let inside = picture_in(&shown, 2.39);
        assert!((inside.y - picture.y).abs() < 0.5 && (inside.height - picture.height).abs() < 0.5);
        // Un 4:3 dans un tampon 16:9 : bandes sur les côtés.
        let old = Box2 {
            width: 800.0 / 3.0,
            ..picture
        };
        let narrow = with_bars(&old, 4.0 / 3.0, 16.0 / 9.0);
        assert_eq!((narrow.y, narrow.height), (50.0, 200.0));
        assert!((narrow.width - 200.0 * 16.0 / 9.0).abs() < 1e-9);
        assert!((narrow.x + narrow.width / 2.0 - (100.0 + 400.0 / 3.0)).abs() < 1e-9);
    }
}
