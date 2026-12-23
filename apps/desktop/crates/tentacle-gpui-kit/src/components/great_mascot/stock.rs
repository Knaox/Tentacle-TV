//! L'IMAGE de la grande mascotte : une seule en mémoire par ton (en couleurs, éteinte), rendue hors du
//! fil de l'interface, partagée par les écrans qui se suivent (serveur, connexion, code) et lâchée une
//! fois qu'aucun ne la montre plus.
use std::sync::Arc;
use std::time::Duration;

use gpui::{App, Global, RenderImage};

use super::drawing::{Part, dimmed, part_svg};

/// Le temps qu'un écran remplace l'autre.
const LINGER: Duration = Duration::from_millis(1500);

#[derive(Clone)]
pub(super) struct Raster {
    pub image: Arc<RenderImage>,
    pub part: Part,
    pixels: (u32, u32),
}

#[derive(Default)]
struct Stock {
    /// En couleurs, éteinte.
    kept: [Option<Raster>; 2],
    /// Une image se rend : pas deux à la fois (une fenêtre qu'on étire en demanderait cent).
    rendering: [bool; 2],
    shown: usize,
}

impl Global for Stock {}

/// Un écran la montre.
pub(super) fn hold(cx: &mut App) {
    cx.default_global::<Stock>().shown += 1;
}

/// Un écran ne la montre plus ; le dernier parti, elle se rend.
pub(super) fn release(cx: &mut App) {
    let stock = cx.default_global::<Stock>();
    stock.shown = stock.shown.saturating_sub(1);
    if stock.shown > 0 {
        return;
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(LINGER).await;
        cx.update(|cx| {
            let stock = cx.default_global::<Stock>();
            if stock.shown > 0 {
                return;
            }
            let kept = std::mem::take(&mut stock.kept);
            for raster in kept.into_iter().flatten() {
                cx.drop_image(raster.image, None);
            }
        });
    })
    .detach();
}

/// L'image à montrer : la bonne, ou celle d'avant le temps que la bonne se rende (elle s'étire).
pub(super) fn raster(part: Part, density: f32, dim: bool, cx: &mut App) -> Option<Raster> {
    let slot = usize::from(dim);
    let pixels = part.pixels(density);
    let stock = cx.default_global::<Stock>();
    let kept = stock.kept[slot].clone();
    let right = kept
        .as_ref()
        .is_some_and(|raster| raster.part == part && raster.pixels == pixels);
    if right || stock.rendering[slot] || part.width < 1.0 || part.height < 1.0 {
        return kept;
    }
    stock.rendering[slot] = true;
    let renderer = cx.svg_renderer();
    let drawn = cx.background_executor().spawn(async move {
        let image = renderer
            .render_single_frame(part_svg(part, pixels).as_bytes(), 1.0)
            .ok()?;
        if dim { darkened(&image) } else { Some(image) }
    });
    cx.spawn(async move |cx| {
        let image = drawn.await;
        cx.update(|cx| {
            let stock = cx.default_global::<Stock>();
            stock.rendering[slot] = false;
            let Some(image) = image else { return };
            let before = stock.kept[slot].replace(Raster { image, part, pixels });
            if let Some(before) = before {
                cx.drop_image(before.image, None);
            }
            cx.refresh_windows();
        });
    })
    .detach();
    kept
}

/// L'image éteinte : chaque pixel passe par `dimmed` (linéaire : juste aussi sous une transparence).
fn darkened(image: &RenderImage) -> Option<Arc<RenderImage>> {
    let size = image.size(0);
    let mut bytes = image.as_bytes(0)?.to_vec();
    for pixel in bytes.as_chunks_mut::<4>().0 {
        let [b, g, r, _] = pixel.map(f32::from);
        let [r, g, b] = dimmed([r, g, b]);
        (pixel[0], pixel[1], pixel[2]) = (b.round() as u8, g.round() as u8, r.round() as u8);
    }
    crate::images::render_image_from_bgra(size.width.0 as u32, size.height.0 as u32, bytes)
}
