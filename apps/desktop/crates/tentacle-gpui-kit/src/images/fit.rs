//! La GÉOMÉTRIE de la boîte d'image : l'adresse remise au cache (taille de décodage, mode, flou)
//! et la place de l'image dans sa boîte.
use gpui::{Bounds, Pixels, Size, point, px, size};

use super::loader::DECODE_FRAGMENT;

/// L'adresse remise au cache : avec la taille de décodage, en pixels
/// physiques, et le mode (`cover` recadré, ou `contain`).
pub(super) fn cache_uri(
    url: &str,
    display: Size<Pixels>,
    scale: f32,
    contain: bool,
    blur: Option<Pixels>,
    saturate: Option<f32>,
) -> String {
    // Flouée, l'image se décode trois rayons plus petite de chaque côté : le flou la rend à la boîte.
    let inset = blur.map_or(0.0, |radius| f32::from(radius) * 6.0);
    let w = ((f32::from(display.width) - inset).max(1.0) * scale).ceil() as u32;
    let h = ((f32::from(display.height) - inset).max(1.0) * scale).ceil() as u32;
    let mode = if contain { ",contain" } else { "" };
    let soft = blur.map_or(String::new(), |radius| {
        format!(",blur={}", (f32::from(radius) * scale).round() as u32)
    });
    // La saturation, en pour cent (`saturate(1.7)` → `sat=170`) : une entrée de cache à part.
    let vivid = saturate.map_or(String::new(), |amount| {
        format!(",sat={}", (amount * 100.0).round() as u32)
    });
    format!("{url}{DECODE_FRAGMENT}{w}x{h}{mode}{soft}{vivid}")
}

/// L'adresse remise au cache pour une seule CASE d'une planche (`ImageBox::tile`) : découpée au décodage.
pub(super) fn with_tile(uri: String, tile: Option<[u32; 4]>) -> String {
    match tile {
        Some([columns, rows, col, row]) => format!("{uri},tile={columns}:{rows}:{col}:{row}"),
        None => uri,
    }
}

/// Où peindre l'image dans sa boîte : `cover` — elle a été recadrée aux
/// proportions de la boîte, elle la remplit ; `contain` — entière, centrée.
pub(super) fn fit_bounds(boxed: Bounds<Pixels>, image: Size<f32>, contain: bool, left: bool) -> Bounds<Pixels> {
    if !contain || image.width <= 0.0 || image.height <= 0.0 {
        return boxed;
    }
    let (bw, bh) = (f32::from(boxed.size.width), f32::from(boxed.size.height));
    let scale = (bw / image.width).min(bh / image.height);
    let (w, h) = (image.width * scale, image.height * scale);
    let x = if left { 0.0 } else { (bw - w) / 2.0 };
    Bounds::new(
        point(boxed.origin.x + px(x), boxed.origin.y + px((bh - h) / 2.0)),
        size(px(w), px(h)),
    )
}

/// Le zoom d'une image, ARRONDI AU TEXEL sur un axe de `texels` texels (D-22). Zoomée, l'image se
/// peint par une DÉCOUPE de sa case d'atlas, que GPUI arrondit en texels entiers, origine et taille
/// chacune de son côté (`Window::paint_image`) : sous un zoom continu, la fenêtre source avançait par
/// à-coups et son échelle oscillait d'un texel d'une image à l'autre — le fond de la bannière
/// VIBRAIT pendant son travelling. Ici la découpe retire un nombre ENTIER de texels, le même de
/// chaque côté : GPUI la reprend telle quelle, et elle ne fait plus qu'avancer d'un texel à la fois,
/// toujours dans le même sens (CEF : `hero-zoom`, une échelle du compositeur).
pub(super) fn texel_zoom(zoom: f32, texels: f32) -> f32 {
    if zoom <= 1.0 || texels < 2.0 {
        return zoom.max(1.0);
    }
    let side = ((texels - texels / zoom) / 2.0).round();
    let kept = (texels - 2.0 * side).max(1.0);
    texels / kept
}

#[cfg(test)]
mod tests {
    use super::{cache_uri, texel_zoom};
    use gpui::{px, size};

    /// Ce que GPUI garde de la case pour ce zoom : (origine, taille) en texels entiers, comme
    /// `Window::paint_image` les arrondit.
    fn kept(zoom: f32, texels: f32) -> (i32, i32) {
        let offset = (1.0 - 1.0 / zoom) / 2.0;
        ((offset * texels).round() as i32, (texels / zoom).round() as i32)
    }

    #[test]
    fn le_zoom_arrondi_au_texel_decoupe_symetriquement_et_ne_recule_jamais() {
        let texels = 2880.0;
        let (mut last_origin, mut last_size) = (0, texels as i32);
        // Le travelling de la bannière : 1 → 1,06 en 240 paliers (`hero-zoom`, steps(240)).
        for step in 0..=240 {
            let zoom = texel_zoom(1.0 + 0.06 * step as f32 / 240.0, texels);
            let (origin, size) = kept(zoom, texels);
            assert_eq!(
                origin * 2 + size,
                texels as i32,
                "palier {step} : découpe non symétrique"
            );
            assert!(
                origin >= last_origin && size <= last_size,
                "palier {step} : la découpe recule"
            );
            assert!(origin - last_origin <= 1, "palier {step} : saut de plus d'un texel");
            (last_origin, last_size) = (origin, size);
        }
        assert!(
            last_origin > 70,
            "le zoom va au bout ({last_origin} texels de chaque côté)"
        );
    }

    #[test]
    fn sans_zoom_rien_ne_change() {
        assert_eq!(texel_zoom(1.0, 1920.0), 1.0);
        assert_eq!(texel_zoom(1.3, 1.0), 1.3);
    }

    #[test]
    fn une_image_flouee_se_decode_plus_petite_de_trois_rayons() {
        let display = size(px(160.0), px(90.0));
        assert_eq!(cache_uri("u", display, 2.0, false, None, None), "u#gpui-decode=320x180");
        assert_eq!(
            cache_uri("u", display, 2.0, false, Some(px(5.0)), None),
            "u#gpui-decode=260x120,blur=10"
        );
        assert_eq!(
            cache_uri("u", display, 2.0, false, Some(px(5.0)), Some(1.7)),
            "u#gpui-decode=260x120,blur=10,sat=170"
        );
    }
}
