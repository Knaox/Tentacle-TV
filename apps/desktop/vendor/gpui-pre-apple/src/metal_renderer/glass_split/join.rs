//! TENTACLE (retouche n° 1, « Mue ») — un verre qui PARAÎT ou s'efface pendant que sa page bouge : son habit reste sous
//! lui et s'éteint à mesure qu'il se montre. Avant, il prenait sa place en une image, au moment où la page se posait : la
//! barre de filtres passait de l'encre au verre d'un coup.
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
