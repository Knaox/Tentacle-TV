//! TENTACLE (retouche n° 1, « Mue ») — quand la géométrie du verre SAUTE d'une image à l'autre : un verre part ou revient,
//! ou une couche « dessus » change nettement de taille (elle prend l'enveloppe des verres de son niveau : la barre de
//! filtres qui retrouve son verre l'étend de la colonne à toute la fenêtre), ou se déplace. Seules ces images-là attendent
//! la carte (`present`) : un menu qui s'ouvre grandit de peu à chaque image, et n'attend rien — son image d'avant reste en
//! place, sans s'étirer (`layer::new_overlay`). PUR, testé.
use gpui::{Bounds, ScaledPixels};

use super::LiveGlass;

/// Un changement de taille de plus d'un huitième, en une image, se voit s'il arrive avant son contenu.
const LEAP: f32 = 0.125;

#[derive(Default)]
pub(super) struct Posed {
    glasses: Vec<(u32, u8)>,
    layers: Vec<Bounds<ScaledPixels>>,
}

fn far(a: f32, b: f32) -> bool {
    (a - b).abs() > a.max(b) * LEAP
}

impl Posed {
    /// Retient ce que cette image pose ; vrai si c'est un saut depuis l'image d'avant.
    pub(super) fn leaps(&mut self, live: &[LiveGlass], layers: impl Iterator<Item = Bounds<ScaledPixels>>) -> bool {
        let same_glasses = self.glasses.len() == live.len()
            && live.iter().all(|glass| self.glasses.contains(&(glass.region.id, glass.level)));
        if !same_glasses {
            self.glasses.clear();
            self.glasses.extend(live.iter().map(|glass| (glass.region.id, glass.level)));
        }
        let mut leaps = !same_glasses;
        let mut count = 0;
        for frame in layers {
            match self.layers.get_mut(count) {
                Some(before) => {
                    leaps |= before.origin != frame.origin
                        || far(before.size.width.0, frame.size.width.0)
                        || far(before.size.height.0, frame.size.height.0);
                    *before = frame;
                }
                None => {
                    leaps = true;
                    self.layers.push(frame);
                }
            }
            count += 1;
        }
        leaps |= self.layers.len() != count;
        self.layers.truncate(count);
        leaps
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, size};

    use super::super::GlassRegion;
    use super::*;

    fn boxed(w: f32, h: f32) -> Bounds<ScaledPixels> {
        Bounds::new(point(ScaledPixels(40.0), ScaledPixels(56.0)), size(ScaledPixels(w), ScaledPixels(h)))
    }

    fn glass(id: u32) -> LiveGlass {
        let bounds = boxed(100.0, 100.0);
        let region = GlassRegion { id, bounds, clip: bounds, radius: 0.0, opacity: 1.0, start: 1, habit: 2, end: 3, joining: false };
        LiveGlass { region, level: 1 }
    }

    #[test]
    fn a_glass_that_comes_back_leaps_a_scroll_does_not() {
        let mut posed = Posed::default();
        assert!(posed.leaps(&[glass(1)], [boxed(392.0, 1690.0)].into_iter()));
        assert!(!posed.leaps(&[glass(1)], [boxed(392.0, 1690.0)].into_iter()));
        // La barre de filtres retrouve son verre.
        assert!(posed.leaps(&[glass(1), glass(2)], [boxed(2728.0, 1690.0)].into_iter()));
        // Un menu s'ouvre : de peu.
        assert!(!posed.leaps(&[glass(2), glass(1)], [boxed(2728.0, 1640.0)].into_iter()));
        // Le même nombre de verres, mais un autre.
        assert!(posed.leaps(&[glass(1), glass(3)], [boxed(2728.0, 1640.0)].into_iter()));
        assert!(posed.leaps(&[], [].into_iter()));
    }
}
