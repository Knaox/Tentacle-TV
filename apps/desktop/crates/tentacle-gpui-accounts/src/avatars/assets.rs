//! La TROUPE embarquée : les 36 portraits dessinés (`apps/web/public/avatars/`, écrits par
//! `brand/avatars/generate.py` — jamais retouchés à la main), chacun en vignette (192, la tuile) et
//! en grand (l'image envoyée à Jellyfin). Embarqués : la galerie marche aussi sans serveur.
use std::sync::{Arc, OnceLock};

use gpui::{Image, ImageFormat};

macro_rules! portrait {
    ($id:literal) => {
        (
            $id,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../apps/web/public/avatars/thumbs/",
                $id,
                ".webp"
            )) as &[u8],
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../apps/web/public/avatars/",
                $id,
                ".webp"
            )) as &[u8],
        )
    };
}

/// (identifiant, vignette, portrait entier).
const PORTRAITS: &[(&str, &[u8], &[u8])] = &[
    portrait!("bambou"),
    portrait!("bandelette"),
    portrait!("bip"),
    portrait!("biscuit"),
    portrait!("braise"),
    portrait!("bulle"),
    portrait!("cape"),
    portrait!("caramel"),
    portrait!("cassandre"),
    portrait!("chargement"),
    portrait!("coa"),
    portrait!("comte"),
    portrait!("drap"),
    portrait!("encore"),
    portrait!("fine"),
    portrait!("flocon"),
    portrait!("frankie"),
    portrait!("glorp"),
    portrait!("goupil"),
    portrait!("huit"),
    portrait!("jonas"),
    portrait!("lanterne"),
    portrait!("licorne"),
    portrait!("machoire"),
    portrait!("minuit"),
    portrait!("mistigri"),
    portrait!("orbite"),
    portrait!("paillette"),
    portrait!("paulette"),
    portrait!("pince"),
    portrait!("plaid"),
    portrait!("pleinelune"),
    portrait!("smoking"),
    portrait!("somnambule"),
    portrait!("valentin"),
    portrait!("zapette"),
];

/// Le portrait entier d'un personnage (WebP), tel qu'il part à Jellyfin.
pub fn portrait(id: &str) -> Option<&'static [u8]> {
    PORTRAITS
        .iter()
        .find(|(known, _, _)| *known == id)
        .map(|(_, _, full)| *full)
}

/// La vignette d'un personnage, décodable par GPUI (gardée : une image par personnage).
pub fn thumb(id: &str) -> Option<Arc<Image>> {
    static THUMBS: OnceLock<Vec<(&'static str, Arc<Image>)>> = OnceLock::new();
    THUMBS
        .get_or_init(|| {
            PORTRAITS
                .iter()
                .map(|(id, thumb, _)| (*id, Arc::new(Image::from_bytes(ImageFormat::Webp, thumb.to_vec()))))
                .collect()
        })
        .iter()
        .find(|(known, _)| *known == id)
        .map(|(_, image)| image.clone())
}

/// Le type d'une image importée, par l'extension de son fichier (JPEG, PNG, WebP) ; autre : rien.
pub fn picked_type(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        Some("image/jpeg")
    } else if lower.ends_with(".png") {
        Some("image/png")
    } else if lower.ends_with(".webp") {
        Some("image/webp")
    } else {
        None
    }
}

/// La base64 d'une image (le corps que le moteur envoie à Jellyfin).
pub fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for (index, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if index <= chunk.len() {
                out.push(TABLE[((word >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_troupe_has_its_thirty_six_portraits() {
        assert_eq!(PORTRAITS.len(), 36);
        assert!(portrait("huit").is_some_and(|bytes| bytes.starts_with(b"RIFF")));
        assert!(portrait("inconnu").is_none());
    }

    #[test]
    fn base64_pads_like_the_standard() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn an_imported_image_says_its_type_by_its_extension() {
        assert_eq!(picked_type("Moi.JPG"), Some("image/jpeg"));
        assert_eq!(picked_type("a.webp"), Some("image/webp"));
        assert_eq!(picked_type("notes.txt"), None);
    }
}
