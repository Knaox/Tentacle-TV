//! LE PROFIL CHOISI RENTRE À LA MAISON : son portrait, ouvert à toute la fenêtre, se range en avatar au pied de la
//! colonne pendant que l'app monte autour de lui. Deux crates y jouent sans se connaître : « Qui regarde ? » peint le
//! portrait, la coquille montre l'app ; l'horloge et la place de l'avatar sont ici.
//!
//! - `begin` : le rideau d'arrivée se lève (la page est prête dessous) ;
//! - `advance` : la racine, une fois par image ; elle dit où est l'avatar ;
//! - `Homecoming::portrait` : le cadre du portrait, de la fenêtre au rond ; `Homecoming::app` : comment l'app se montre.
//!
//! Un geste n'attend rien : l'app est cliquable dès la première image.
use std::cell::{Cell, RefCell};
use std::time::Instant;

use gpui::{Bounds, Pixels, SceneZoom, Size, Window, point, px, size};

use super::plane::Shown;
use super::spring::{Clock, GRAND, Sprung};
use crate::device;

/// L'app monte de tant (une part de la fenêtre) en se posant : un peu plus grande au départ, elle ne laisse jamais voir un bord.
const FROM_BELOW: f32 = 0.036;
const FROM_LARGER: f32 = 1.09;
/// À cette part du trajet, le portrait est un ROND : c'est un rond qui voyage, pas un écran qui s'écrase.
const ROUND: f32 = 0.46;
/// Il est au-dessus de l'avatar avant d'en avoir la taille : on n'en voit jamais deux.
const LEADS: f32 = 1.7;

#[derive(Clone, Copy, Debug)]
pub struct Homecoming {
    clock: Clock,
    along: Sprung,
    /// Où l'avatar se posera, une fois la colonne à sa place ; de combien elle entre.
    face: Option<Bounds<Pixels>>,
    aside: Pixels,
}

thread_local! {
    static COVERED: Cell<bool> = const { Cell::new(false) };
    static NOW: RefCell<Option<Homecoming>> = const { RefCell::new(None) };
}

/// Le portrait ouvert couvre toute l'app, qui se pose dessous : ses verres natifs attendent qu'il se range — un verre vivant
/// ferait passer le portrait dans une couche à lui, le temps qu'il bouge.
pub fn cover(on: bool) {
    COVERED.set(on);
}

pub fn covered() -> bool {
    COVERED.get()
}

/// Le portrait part. Mouvement réduit : rien (`false`), le rideau se fond.
pub fn begin() -> bool {
    if device::reduced_motion() {
        return false;
    }
    NOW.set(Some(Homecoming {
        clock: Clock::new(),
        along: Sprung::toward(0.0, 1.0),
        face: None,
        aside: px(0.0),
    }));
    true
}

/// Celui qui se joue à cette image.
pub fn now() -> Option<Homecoming> {
    NOW.with_borrow(|now| *now)
}

/// Une image de plus ; `face` : le rond du compte, dans la fenêtre ; `aside` : la colonne et sa marge. À appeler par la
/// racine, avant tout.
pub fn advance(face: Option<Bounds<Pixels>>, aside: Pixels, window: &mut Window) {
    NOW.with_borrow_mut(|now| {
        let Some(home) = now else { return };
        let dt = home.clock.tick(Instant::now());
        home.along.step(GRAND, dt);
        home.aside = aside;
        home.face = face.or(home.face);
        if home.along.rests(0.002) {
            *now = None;
        } else {
            window.request_animation_frame();
        }
    });
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Homecoming {
    /// L'avancée, de 0 à 1.
    pub fn along(&self) -> f32 {
        self.along.value.clamp(0.0, 1.0)
    }

    /// Le cadre du portrait et ses coins. Il vise l'avatar là où la colonne le porte à cette image : il le couvre d'un
    /// bout à l'autre. Sans rond où se poser (pas de colonne), il se réduit au milieu.
    pub fn portrait(&self, window: Size<Pixels>) -> (Bounds<Pixels>, Pixels) {
        let whole = Bounds::new(point(px(0.0), px(0.0)), window);
        let mut to = Bounds::centered_at(whole.center(), size(px(34.0), px(34.0)));
        if let Some(face) = self.face {
            to = face;
            to.origin.x -= self.aside * (1.0 - self.along.value);
        }
        let mix = |a: Pixels, b: Pixels, t: f32| a + (b - a) * t;
        let t = self.along.value;
        let height = mix(whole.size.height, to.size.height, t).max(px(1.0));
        let wide = window.width / window.height;
        let sides = size(height * (wide + (1.0 - wide) * smooth(0.0, ROUND, t)), height);
        let near = 1.0 - (1.0 - t).max(0.0).powf(LEADS);
        let middle = point(
            mix(whole.center().x, to.center().x, near),
            mix(whole.center().y, to.center().y, near),
        );
        let radius = sides.width.min(sides.height) / 2.0 * smooth(0.0, ROUND, t);
        (Bounds::centered_at(middle, sides), radius)
    }

    /// Ce qu'on voit du portrait : entier jusqu'à ce que l'avatar prenne sa place.
    pub fn portrait_opacity(&self) -> f32 {
        1.0 - smooth(0.965, 0.998, self.along.value)
    }

    /// Le nom et l'ombre qui le porte s'éteignent tout de suite.
    pub fn words_opacity(&self) -> f32 {
        1.0 - smooth(0.0, 0.16, self.along.value)
    }

    /// L'app : elle monte et se pose.
    pub fn app(&self, window: Size<Pixels>) -> Shown {
        let left = 1.0 - self.along.value;
        let factor = 1.0 + (FROM_LARGER - 1.0) * left;
        let (w, h) = (f32::from(window.width), f32::from(window.height));
        Shown {
            zoom: Some(SceneZoom {
                factor,
                offset: point(
                    px(w * (1.0 - factor) / 2.0),
                    px(h * ((1.0 - factor) / 2.0 + FROM_BELOW * left)),
                ),
                clip: Bounds::new(point(px(0.0), px(0.0)), window),
                hidden: false,
            }),
            opacity: smooth(0.0, 0.3, self.along.value),
            frozen: false,
            glass: 0.0,
        }
    }

    /// La colonne : elle entre par la gauche, l'avatar déjà en route vers elle.
    pub fn column(&self, window: Size<Pixels>) -> Shown {
        let left = 1.0 - self.along.value;
        Shown {
            zoom: Some(SceneZoom {
                factor: 1.0,
                offset: point(-self.aside * left, px(0.0)),
                clip: Bounds::new(point(px(0.0), px(0.0)), window),
                hidden: false,
            }),
            opacity: 1.0,
            frozen: false,
            glass: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(value: f32) -> Homecoming {
        Homecoming {
            clock: Clock::new(),
            along: Sprung::at(value),
            aside: px(226.0),
            face: Some(Bounds::new(point(px(26.0), px(840.0)), size(px(34.0), px(34.0)))),
        }
    }

    #[test]
    fn the_portrait_fills_the_window_then_is_the_avatar() {
        let window = size(px(1440.0), px(900.0));
        let (whole, square) = at(0.0).portrait(window);
        assert_eq!((whole.size, square), (window, px(0.0)));
        let (face, round) = at(1.0).portrait(window);
        assert_eq!(
            (face.origin, face.size),
            (point(px(26.0), px(840.0)), size(px(34.0), px(34.0)))
        );
        assert_eq!(round, px(17.0));
        // À mi-course, un rond.
        let (half, round) = at(0.5).portrait(window);
        assert!(
            (half.size.width - half.size.height).abs() < px(0.01) && (round * 2.0 - half.size.width).abs() < px(0.01)
        );
    }

    #[test]
    fn the_app_ends_exactly_at_its_place() {
        let window = size(px(1440.0), px(900.0));
        let app = at(1.0).app(window);
        let zoom = app.zoom.expect("une homothétie");
        assert_eq!(
            (zoom.factor, zoom.offset, app.opacity),
            (1.0, point(px(0.0), px(0.0)), 1.0)
        );
        assert!(at(0.0).app(window).opacity == 0.0 && at(1.0).portrait_opacity() == 0.0);
        // En route, elle déborde de la fenêtre de tous les côtés : aucun bord ne se voit.
        for part in [0.0, 0.3, 0.7, 0.95] {
            let zoom = at(part).app(window).zoom.expect("une homothétie");
            let (top, bottom) = (zoom.offset.y, zoom.offset.y + window.height * zoom.factor);
            assert!(
                zoom.offset.x <= px(0.0) && top <= px(0.0) && bottom >= window.height,
                "{part}"
            );
        }
    }
}
