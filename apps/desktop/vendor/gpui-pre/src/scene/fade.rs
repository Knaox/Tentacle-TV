//! TENTACLE (retouche n° 2) : LA SCÈNE FONDUE — ce qui se peint ensuite est montré à une OPACITÉ, multipliée dans
//! les primitives à leur entrée dans la scène, comme l'échelle (`zoom.rs`). L'opacité d'un élément, elle, se lit au
//! rendu : elle redessine à chaque image toute vue gardée en cache. Ici la vue se rejoue telle quelle : le fondu
//! d'une page entière ne coûte que sa copie. Une couleur ou une texture à la fois, comme l'opacité d'un élément :
//! ce qui se superpose dans la page se voit au travers.
use super::Primitive;

/// Le fondu d'une image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneFade {
    /// De 0 (peint, pas montré) à 1 (tel quel).
    pub opacity: f32,
    /// Les quads dont la bordure porte cette teinte, À L'IDENTIQUE, ne sont pas montrés : les sentinelles du verre
    /// natif, qui se poserait à l'échelle 1 par-dessus une page en mouvement.
    pub without_border_hue: Option<f32>,
}

impl SceneFade {
    /// Applique le fondu ; rend faux si la primitive ne se voit pas.
    pub(super) fn apply(&self, primitive: &mut Primitive) -> bool {
        if self.opacity <= 0.0 {
            return false;
        }
        if let (Primitive::Quad(quad), Some(hue)) = (&*primitive, self.without_border_hue)
            && quad.border_color.h == hue
        {
            return false;
        }
        if self.opacity >= 1.0 {
            return true;
        }
        let k = self.opacity;
        match primitive {
            Primitive::Shadow(shadow) => shadow.color = shadow.color.opacity(k),
            Primitive::Quad(quad) => {
                quad.background = quad.background.opacity(k);
                quad.border_color = quad.border_color.opacity(k);
            }
            Primitive::Path(path) => path.color = path.color.opacity(k),
            Primitive::Underline(underline) => underline.color = underline.color.opacity(k),
            Primitive::MonochromeSprite(sprite) => sprite.color = sprite.color.opacity(k),
            Primitive::SubpixelSprite(sprite) => sprite.color = sprite.color.opacity(k),
            Primitive::PolychromeSprite(sprite) => sprite.opacity *= k,
            // Une image vidéo n'a pas d'opacité : elle reste entière.
            Primitive::Surface(_) => {}
        }
        true
    }
}
