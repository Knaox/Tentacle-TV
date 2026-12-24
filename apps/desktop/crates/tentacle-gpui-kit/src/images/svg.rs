//! Un SVG reçu comme image (E-2) : rendu par resvg — déjà là pour les icônes de GPUI, aucun crate de
//! plus — à la taille de la boîte, puis la suite du décodage (recadrage, flou) comme toute image. CEF
//! les montre (un logo de titre que Jellyfin tient de TMDB en SVG, l'image d'une extension) ; le bureau
//! les refusait : « The image format could not be determined ».
//!
//! Rien d'extérieur : un `href` vers un fichier n'est jamais lu (seules les données embarquées `data:`
//! le sont), aucune police du système n'est chargée (un texte sans police n'est pas dessiné ; un logo
//! est fait de tracés), et le plus grand côté rendu est borné.
use anyhow::{Context as _, Result, anyhow};
use resvg::{tiny_skia, usvg};

use super::loader::DecodeCap;

/// Le plus grand côté rendu : un SVG peut annoncer n'importe quelle taille.
const MAX_SIDE: f32 = 4096.0;

/// Les pixels (RGBA, alpha droit) d'un SVG, à la taille qui couvre (`cover`) ou tient dans (`contain`)
/// la boîte demandée ; sans boîte, à sa taille propre.
pub(super) fn rasterize(bytes: &[u8], cap: Option<DecodeCap>) -> Result<image::RgbaImage> {
    let mut options = usvg::Options::default();
    options.image_href_resolver.resolve_string = Box::new(|_, _| None);
    let tree = usvg::Tree::from_data(bytes, &options).context("SVG")?;
    let (width, height) = (tree.size().width(), tree.size().height());
    let scale = match cap {
        Some(cap) if cap.contain => (cap.width as f32 / width).min(cap.height as f32 / height),
        Some(cap) => (cap.width as f32 / width).max(cap.height as f32 / height),
        None => 1.0,
    }
    .min(MAX_SIDE / width.max(height));
    let pixel_width = ((width * scale).round() as u32).max(1);
    let pixel_height = ((height * scale).round() as u32).max(1);
    let mut pixmap = tiny_skia::Pixmap::new(pixel_width, pixel_height)
        .ok_or_else(|| anyhow!("SVG : taille {pixel_width}×{pixel_height}"))?;
    let transform = tiny_skia::Transform::from_scale(pixel_width as f32 / width, pixel_height as f32 / height);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    // tiny-skia rend en alpha PRÉMULTIPLIÉ ; la suite du décodage, comme le crate `image`, en alpha droit.
    let straight: Vec<u8> = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();
    image::RgbaImage::from_raw(pixel_width, pixel_height, straight).ok_or_else(|| anyhow!("SVG : tampon"))
}

#[cfg(test)]
mod tests {
    use super::{DecodeCap, rasterize};

    const RED: &[u8] =
        br##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="5"><rect width="10" height="5" fill="#ff0000"/></svg>"##;

    fn cap(width: u32, height: u32, contain: bool) -> Option<DecodeCap> {
        Some(DecodeCap {
            width,
            height,
            contain,
            blur: 0,
            saturate: 100,
            tile: None,
        })
    }

    #[test]
    fn un_svg_se_rend_a_la_taille_de_sa_boite() {
        let image = rasterize(RED, cap(40, 40, true)).expect("rendu");
        assert_eq!(
            image.dimensions(),
            (40, 20),
            "contain : il tient dans la boîte, à ses proportions"
        );
        assert_eq!(image.get_pixel(20, 10).0, [255, 0, 0, 255]);
        let image = rasterize(RED, cap(40, 40, false)).expect("rendu");
        assert_eq!(image.dimensions(), (80, 40), "cover : il la couvre (recadré ensuite)");
        assert_eq!(
            rasterize(RED, None).expect("rendu").dimensions(),
            (10, 5),
            "sans boîte : sa taille"
        );
    }

    #[test]
    fn un_svg_ne_lit_jamais_un_fichier_et_n_annonce_pas_n_importe_quelle_taille() {
        let reads = br#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><image href="/etc/hosts" width="8" height="8"/></svg>"#;
        let image = rasterize(reads, None).expect("rendu sans le fichier");
        assert!(image.pixels().all(|pixel| pixel.0[3] == 0), "rien de dessiné");
        let huge = br#"<svg xmlns="http://www.w3.org/2000/svg" width="100000" height="50000"></svg>"#;
        assert_eq!(rasterize(huge, None).expect("rendu").dimensions(), (4096, 2048));
        assert!(rasterize(b"<svg", None).is_err());
    }
}
