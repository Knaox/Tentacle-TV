//! Une image fabriquée À LA MAIN (pixels calculés : un dégradé du CSS que GPUI ne sait pas peindre,
//! une lueur floutée) — la porte des zones vers `RenderImage`, qui ne dépendent pas de `image`.
//! Ajoutée par `fiche` (vague 4) : voiles et lueur de la scène de la fiche.
use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, RgbaImage};

/// Une image de `width` × `height` à partir de ses pixels BGRA droits (le format des textures de
/// GPUI) ; `None` si le tampon n'a pas la bonne taille. À rendre par `App::drop_image` quand elle
/// ne sert plus (elle n'est pas dans le cache du kit).
pub fn render_image_from_bgra(width: u32, height: u32, bgra: Vec<u8>) -> Option<Arc<RenderImage>> {
    let buffer = RgbaImage::from_raw(width, height, bgra)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(buffer)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_taille_du_tampon_fait_foi() {
        assert!(render_image_from_bgra(2, 2, vec![0; 16]).is_some());
        assert!(render_image_from_bgra(2, 2, vec![0; 15]).is_none());
    }
}
