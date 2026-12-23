//! TENTACLE (retouche n° 1) : LA SCÈNE À L'ÉCHELLE — ce qui se peint ensuite est montré agrandi ou réduit d'un
//! facteur UNIQUE, déplacé, et rogné. GPUI n'a pas de transformation d'arbre ; mais une homothétie de l'image se
//! fait sur les primitives elles-mêmes, ici, avant tout rendu : bornes, découpes, rayons, traits et sommets sont
//! multipliés, les textures (glyphes, affiches) restent celles de l'échelle 1 et le filtre linéaire les réduit.
//! Aucun rendu (Metal, wgpu, DirectX), aucun nuanceur n'est touché : le même code sert les trois systèmes.
//!
//! Ni la mise en page ni la souris ne changent : l'app se croit à sa place. Une zone de saisie posée par-dessus
//! (`occlude`) la garde des clics pendant ce temps.
use super::Primitive;
use crate::{Bounds, ContentMask, Pixels, Point, ScaledPixels, point};

/// L'homothétie d'une image : un point `p` se montre en `p × factor + offset`, et rien ne se voit hors de `clip`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneZoom<P: Clone + std::fmt::Debug + Default + PartialEq> {
    /// Le facteur (1 : la taille d'origine).
    pub factor: f32,
    /// Le déplacement, APRÈS le facteur.
    pub offset: Point<P>,
    /// Le rectangle où elle se voit, dans le repère de la fenêtre.
    pub clip: Bounds<P>,
    /// Peinte (ses textures montent, ses vues vivent), pas montrée.
    pub hidden: bool,
}

impl SceneZoom<Pixels> {
    pub(crate) fn scale(&self, factor: f32) -> SceneZoom<ScaledPixels> {
        SceneZoom {
            factor: self.factor,
            offset: self.offset.scale(factor),
            clip: self.clip.scale(factor),
            hidden: self.hidden,
        }
    }
}

impl SceneZoom<ScaledPixels> {
    fn point(&self, at: Point<ScaledPixels>) -> Point<ScaledPixels> {
        point(
            at.x * self.factor + self.offset.x,
            at.y * self.factor + self.offset.y,
        )
    }

    pub(super) fn bounds(&self, bounds: Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
        Bounds {
            origin: self.point(bounds.origin),
            size: bounds.size.map(|side| side * self.factor),
        }
    }

    fn mask(&self, mask: &ContentMask<ScaledPixels>) -> ContentMask<ScaledPixels> {
        ContentMask {
            bounds: self.bounds(mask.bounds).intersect(&self.clip),
        }
    }

    /// Un sprite tourné garde sa rotation : le pivot suit l'homothétie.
    fn turned(&self, transformation: &mut super::TransformationMatrix) {
        let [[a, b], [c, d]] = transformation.rotation_scale;
        let [x, y] = transformation.translation;
        let (dx, dy) = (self.offset.x.0, self.offset.y.0);
        transformation.translation = [
            self.factor * x + dx - (a * dx + b * dy),
            self.factor * y + dy - (c * dx + d * dy),
        ];
    }

    pub(super) fn apply(&self, primitive: &mut Primitive) {
        let k = self.factor;
        match primitive {
            Primitive::Shadow(shadow) => {
                shadow.bounds = self.bounds(shadow.bounds);
                shadow.element_bounds = self.bounds(shadow.element_bounds);
                shadow.content_mask = self.mask(&shadow.content_mask);
                shadow.corner_radii = shadow.corner_radii.map(|radius| *radius * k);
                shadow.element_corner_radii = shadow.element_corner_radii.map(|radius| *radius * k);
                shadow.blur_radius = shadow.blur_radius * k;
            }
            Primitive::Quad(quad) => {
                quad.bounds = self.bounds(quad.bounds);
                quad.content_mask = self.mask(&quad.content_mask);
                quad.corner_radii = quad.corner_radii.map(|radius| *radius * k);
                quad.border_widths = quad.border_widths.map(|width| *width * k);
            }
            Primitive::Path(path) => {
                path.bounds = self.bounds(path.bounds);
                path.content_mask = self.mask(&path.content_mask);
                for vertex in &mut path.vertices {
                    vertex.xy_position = self.point(vertex.xy_position);
                    vertex.content_mask = path.content_mask.clone();
                }
            }
            Primitive::Underline(underline) => {
                underline.bounds = self.bounds(underline.bounds);
                underline.content_mask = self.mask(&underline.content_mask);
                underline.thickness = underline.thickness * k;
            }
            Primitive::MonochromeSprite(sprite) => {
                sprite.bounds = self.bounds(sprite.bounds);
                sprite.content_mask = self.mask(&sprite.content_mask);
                self.turned(&mut sprite.transformation);
            }
            Primitive::SubpixelSprite(sprite) => {
                sprite.bounds = self.bounds(sprite.bounds);
                sprite.content_mask = self.mask(&sprite.content_mask);
                self.turned(&mut sprite.transformation);
            }
            Primitive::PolychromeSprite(sprite) => {
                sprite.bounds = self.bounds(sprite.bounds);
                sprite.content_mask = self.mask(&sprite.content_mask);
                sprite.corner_radii = sprite.corner_radii.map(|radius| *radius * k);
            }
            Primitive::Surface(surface) => {
                surface.bounds = self.bounds(surface.bounds);
                surface.content_mask = self.mask(&surface.content_mask);
            }
        }
    }
}
