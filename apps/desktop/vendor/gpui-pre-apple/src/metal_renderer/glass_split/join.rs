//! TENTACLE (retouche n° 1, « Mue ») — un verre qui PARAÎT : son habit reste sous lui et s'éteint à mesure qu'il se montre ;
//! son contenu, peint dans la page tant qu'il n'y avait pas de verre, passe dans sa couche en fondu. Avant, tout changeait
//! de place en une image : la barre de filtres passait de l'encre au verre d'un coup, et — le cadre d'une couche arrivant
//! parfois avant son image (`present`) — la colonne se voyait en double. Ici, à chaque bout du fondu, ce qui arrive ou part
//! est transparent : une trame d'écart ne se voit pas.
use gpui::{Bounds, ContentMask, Path, PolychromeSprite, Quad, ScaledPixels, Shadow, SubpixelSprite, Underline};
use gpui::{MonochromeSprite, PaintSurface};

use super::LiveGlass;

/// Les verres de cette image qui paraissent (`GlassRegion::joining`).
pub(super) struct Joins<'a>(&'a [LiveGlass]);

impl<'a> Joins<'a> {
    pub(super) fn of(live: &'a [LiveGlass]) -> Option<Self> {
        live.iter().any(|glass| glass.region.joining).then_some(Self(live))
    }

    /// Ce qui reste de cette primitive, si c'est l'habit d'un verre qui paraît.
    fn left(&self, order: u32, bounds: &Bounds<ScaledPixels>) -> Option<f32> {
        self.0
            .iter()
            .map(|glass| &glass.region)
            .find(|region| {
                region.joining && order > region.start && order < region.habit && bounds.intersects(&region.bounds)
            })
            .map(|region| 1.0 - region.opacity)
    }

    /// Le contenu d'un verre qui paraît, au premier niveau : `primitive` devient ce qui en reste dans la PAGE, et sa part
    /// dans la couche du verre est rendue. À mi-chemin les deux sont pleines : rien ne pâlit.
    pub(super) fn crosses<P: Habit + Clone>(&self, code: u8, primitive: &mut P) -> Option<P> {
        let glass = self.0.get((code as usize).checked_sub(1)?)?;
        if !glass.region.joining || glass.level != 1 {
            return None;
        }
        let seen = glass.region.opacity.clamp(0.0, 1.0);
        let mut over = primitive.clone();
        over.fade((2.0 * seen).min(1.0));
        primitive.fade((2.0 * (1.0 - seen)).min(1.0));
        Some(over)
    }

    pub(super) fn dim<P: Habit>(&self, primitive: &mut P) {
        let (order, bounds, mask) = primitive.place();
        if let Some(left) = self.left(order, &bounds.intersect(&mask.bounds)) {
            primitive.fade(left);
        }
    }
}

/// Une primitive qui peut être l'habit d'une surface.
pub(super) trait Habit {
    fn place(&self) -> (u32, Bounds<ScaledPixels>, &ContentMask<ScaledPixels>);
    fn fade(&mut self, left: f32);
}

macro_rules! habit {
    ($ty:ty, |$p:ident, $left:ident| $fade:expr) => {
        impl Habit for $ty {
            fn place(&self) -> (u32, Bounds<ScaledPixels>, &ContentMask<ScaledPixels>) {
                (self.order, self.bounds, &self.content_mask)
            }
            fn fade(&mut self, $left: f32) {
                let $p = self;
                $fade;
            }
        }
    };
}

habit!(Shadow, |p, left| p.color = p.color.opacity(left));
habit!(Quad, |p, left| {
    p.background = p.background.opacity(left);
    p.border_color = p.border_color.opacity(left);
});
habit!(Path<ScaledPixels>, |p, left| p.color = p.color.opacity(left));
habit!(Underline, |p, left| p.color = p.color.opacity(left));
habit!(MonochromeSprite, |p, left| p.color = p.color.opacity(left));
habit!(SubpixelSprite, |p, left| p.color = p.color.opacity(left));
habit!(PolychromeSprite, |p, left| p.opacity *= left);
habit!(PaintSurface, |_p, _left| ());
