//! LA TAILLE d'un logo : la même SURFACE à l'œil que le titre géant qu'il remplace, quelle que soit sa forme.
//! Réglé à la largeur, un logo très large serait un trait et un logo carré un pavé.
use gpui::{Pixels, Size, px, size};

/// La surface d'un titre écrit, en carrés de son corps : « Tears of Steel » en couvre trois (708 × 112 à 161).
const AREA: f32 = 3.0;
/// La part d'encre du cadre d'un titre écrit. Un logo plus plein pèse plus lourd : il rapetisse un peu.
const DENSITY: f32 = 0.45;
const DENSITY_WEIGHT: f32 = 0.3;
const DENSITY_RANGE: (f32, f32) = (0.85, 1.25);
/// Un logo carré ou sur trois lignes ne monte pas plus haut, en corps du titre.
const TALLEST: f32 = 1.5;
/// L'agrandissement d'un petit fichier, en pixels de l'écran, avant qu'il ne se voie.
const STRETCH: f32 = 1.5;
/// En deçà de cette part de la surface voulue, un fichier trop petit ne vaut pas le titre écrit.
const WORTH: f32 = 0.45;

/// La place offerte, et le titre qu'il faut égaler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// Le corps du titre écrit.
    pub points: f32,
    pub width: f32,
    /// Une hauteur à ne pas dépasser ; `None` : celle de la règle.
    pub height: Option<f32>,
}

/// Le cadre utile d'un logo, sans ses marges transparentes : ses pixels, et la part qu'il en encre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub width: f32,
    pub height: f32,
    pub density: f32,
}

/// La taille de ce logo dans cette place, à cette échelle d'écran ; `None` : le fichier est trop petit pour y
/// être net, le titre écrit fait mieux. PUR.
pub fn fit(shape: Shape, room: Room, scale: f32) -> Option<Size<Pixels>> {
    if shape.width < 1.0 || shape.height < 1.0 {
        return None;
    }
    let aspect = shape.width / shape.height;
    let (low, high) = DENSITY_RANGE;
    let weight = (DENSITY / shape.density.max(0.01))
        .powf(DENSITY_WEIGHT)
        .clamp(low, high);
    let wanted = AREA * room.points * room.points * weight;
    let tallest = room.height.unwrap_or(room.points * TALLEST);
    let height = (wanted / aspect).sqrt().min(tallest).min(room.width / aspect);
    let sharp = shape.height * STRETCH / scale.max(0.1);
    let kept = height.min(sharp);
    if kept < height && (kept * kept * aspect) < WORTH * (height * height * aspect) {
        return None;
    }
    Some(size(px(kept * aspect), px(kept)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Room = Room {
        points: 161.0,
        width: 1000.0,
        height: None,
    };

    fn at(width: f32, height: f32) -> Size<Pixels> {
        let shape = Shape {
            width,
            height,
            density: 0.45,
        };
        fit(shape, ROOM, 2.0).expect("montré")
    }

    /// La règle qui écrivait le nom à la place des logos (24/12) : le fichier d'une carte, à 120 de haut, ne vaut pas
    /// un titre géant ; à la hauteur commune, si — du logo le plus trapu au plus étiré.
    #[test]
    fn a_logo_asked_at_the_common_height_is_sharp_enough_for_a_giant_title() {
        let shown = |aspect: f32, height: f32| {
            let shape = Shape {
                width: height * aspect,
                height,
                density: 0.45,
            };
            fit(shape, ROOM, 2.0).is_some()
        };
        for aspect in [1.0, 1.6, 2.6, 4.0, 8.0] {
            assert!(shown(aspect, super::super::FILE_HEIGHT as f32), "{aspect}");
        }
        assert!(!shown(1.6, 120.0) && !shown(2.6, 120.0));
    }

    #[test]
    fn a_wide_logo_and_a_square_one_weigh_the_same_as_the_giant_title() {
        let area = |s: Size<Pixels>| f32::from(s.width) * f32::from(s.height);
        let title = 708.0 * 112.0;
        for shape in [(2400.0, 300.0), (900.0, 300.0), (420.0, 320.0)] {
            let share = area(at(shape.0, shape.1)) / title;
            assert!((0.9..1.1).contains(&share), "{shape:?} {share}");
        }
        // Un carré s'arrête à une hauteur, un très large à la place : l'image et les mots respirent.
        assert!(f32::from(at(320.0, 320.0).height) <= 161.0 * TALLEST);
        assert!(f32::from(at(4000.0, 200.0).width) <= 1000.0);
    }

    #[test]
    fn a_full_logo_is_a_little_smaller_than_an_airy_one() {
        let height = |density| {
            let shape = Shape {
                width: 900.0,
                height: 300.0,
                density,
            };
            f32::from(fit(shape, ROOM, 2.0).expect("montré").height)
        };
        assert!(height(0.9) < height(0.45) && height(0.45) < height(0.2));
    }

    #[test]
    fn a_tiny_file_leaves_its_place_to_the_written_title() {
        let tiny = Shape {
            width: 200.0,
            height: 60.0,
            density: 0.45,
        };
        assert_eq!(fit(tiny, ROOM, 2.0), None);
        // Dans l'en-tête du lecteur, il suffit.
        let bar = Room {
            points: 44.0,
            width: 900.0,
            height: Some(40.0),
        };
        assert!(fit(tiny, bar, 2.0).is_some());
    }
}
