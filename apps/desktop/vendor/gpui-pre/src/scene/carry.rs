//! TENTACLE (retouche n° 2) : la part de la SCÈNE dans une vue portée (`window/carry.rs`). Ses primitives sont gardées
//! avec leurs seules découpes à elles ; ce que ses parents en laissent voir est un rectangle à part, remis à chaque
//! image. Rejouées plus loin, elles se déplacent d'un nombre entier de pixels.
use std::ops::Range;

use super::{PaintOperation, Primitive, Scene, SceneZoom};
use crate::{Bounds, Point, ScaledPixels, point};

/// Un déplacement sans découpe.
fn moved(by: Point<ScaledPixels>) -> SceneZoom<ScaledPixels> {
    const FAR: f32 = 1.0e9;
    let corner = |at: f32| point(ScaledPixels(at), ScaledPixels(at));
    SceneZoom {
        factor: 1.0,
        offset: by,
        clip: Bounds::from_corners(corner(-FAR), corner(FAR)),
        hidden: false,
    }
}

impl Scene {
    /// Une vue portée commence : ce qui suit ne se voit qu'à travers `within` (et les vues qui la contiennent).
    pub(crate) fn push_carry(&mut self, within: Bounds<ScaledPixels>) {
        let seen = self.carry_clip(within);
        self.carry.push(seen);
        self.paint_operations.push(PaintOperation::StartCarry(within));
    }

    pub(crate) fn pop_carry(&mut self) {
        self.carry.pop();
        self.paint_operations.push(PaintOperation::EndCarry);
    }

    /// Ce qu'on voit de `bounds`.
    pub(super) fn carry_clip(&self, bounds: Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
        self.carry.last().map_or(bounds, |clip| bounds.intersect(clip))
    }

    pub(super) fn clip_carried(&self, primitive: &mut Primitive) {
        let Some(clip) = self.carry.last() else {
            return;
        };
        let mask = match primitive {
            Primitive::Shadow(shadow) => &mut shadow.content_mask,
            Primitive::Quad(quad) => &mut quad.content_mask,
            Primitive::Path(path) => {
                let mask = path.content_mask.bounds.intersect(clip);
                for vertex in &mut path.vertices {
                    vertex.content_mask.bounds = mask;
                }
                &mut path.content_mask
            }
            Primitive::Underline(underline) => &mut underline.content_mask,
            Primitive::MonochromeSprite(sprite) => &mut sprite.content_mask,
            Primitive::SubpixelSprite(sprite) => &mut sprite.content_mask,
            Primitive::PolychromeSprite(sprite) => &mut sprite.content_mask,
            Primitive::Surface(surface) => &mut surface.content_mask,
        };
        mask.bounds = mask.bounds.intersect(clip);
    }

    /// Rejoue ces opérations de l'image d'avant, déplacées de `by`.
    pub(crate) fn replay_moved(&mut self, range: Range<usize>, before: &Scene, by: Point<ScaledPixels>) {
        let shift = (by != Point::default()).then(|| moved(by));
        let place = |bounds: Bounds<ScaledPixels>| shift.map_or(bounds, |shift| shift.bounds(bounds));
        for operation in &before.paint_operations[range] {
            match operation {
                PaintOperation::Primitive(primitive) => {
                    let mut primitive = primitive.clone();
                    if let Some(shift) = &shift {
                        shift.apply(&mut primitive);
                    }
                    self.insert_primitive(primitive);
                }
                PaintOperation::StartLayer(bounds) => self.push_layer(place(*bounds)),
                PaintOperation::EndLayer => self.pop_layer(),
                PaintOperation::StartCarry(within) => self.push_carry(place(*within)),
                PaintOperation::EndCarry => self.pop_carry(),
                // Retouche n° 6 : sa clé se relit, il se montre où il en est MAINTENANT.
                PaintOperation::StartMove(id, bounds, within) => self.push_move(*id, place(*bounds), place(*within)),
                PaintOperation::EndMove => self.pop_move(),
                PaintOperation::Parts(id) => self.mark_parting(*id), // Retouche n° 8.
            }
        }
    }
}
