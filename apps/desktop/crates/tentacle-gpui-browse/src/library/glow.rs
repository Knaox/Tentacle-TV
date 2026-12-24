//! La LUEUR DE RACCORD de la bannière — `HeroAmbilight` de `LibraryHero.tsx` : le fond tiré au sort,
//! réduit à 128 de large (`banner_halo_url` du moteur), flouté et saturé par le kit
//! (`tentacle_gpui_kit::paint::glow`, la même que la fiche), posé sur le bas de la bannière dans une
//! boîte de sa hauteur plus 350 (`h-[calc(48vh+350px)]`) : sa bande pleine tombe sur la couture,
//! 150 points débordent dans la page.
//!
//! Écarts assumés : en CLAIR, rien (la fusion `screen` sur la page nacrée est presque neutre, et le kit
//! la rend pour une page sombre — elle salirait) ; démontée une fois la bannière sortie de l'écran
//! (`useInViewport`, marge de 200), comme le web.
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, Corners, Pixels, RenderImage, Styled, Window, canvas, div, point, prelude::*, px, size,
};
use tentacle_gpui_kit::paint::glow::{CELL, GlowCache};
use tentacle_gpui_kit::{carry, images, page, theme};

/// Ce que la lueur ajoute sous la bannière (`h-[calc(48vh+350px)]`).
const BELOW: f32 = 350.0;
/// La marge de `useInViewport("200px")`.
const VIEWPORT_MARGIN: f32 = 200.0;

/// La couche de la lueur, ou rien (pas de source, image pas encore là, thème clair, hors de l'écran).
pub(super) fn layer(
    cache: &mut GlowCache,
    halo_url: Option<String>,
    (width, banner_height): (f32, f32),
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let height = banner_height + BELOW;
    let dark = theme::mode() == theme::ThemeMode::Dark;
    if !dark {
        return None;
    }
    // Loin de l'écran, sa boîte seule : elle guette son retour.
    let place = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(height))
        .child(carry::watch(VIEWPORT_MARGIN));
    if f32::from(page::scroll_top(cx)) > height + VIEWPORT_MARGIN {
        return Some(place.into_any_element());
    }
    let pipeline = images::pipeline(cx);
    let source = match pipeline.update(cx, |pipeline, cx| pipeline.fetch(halo_url?, window, cx)) {
        Some(Ok(image)) => image,
        _ => return None,
    };
    let image = cache.get(&source, width, height, window, cx)?;
    Some(place.child(stretched(image)).into_any_element())
}

/// La texture basse définition étirée sur sa boîte : un texel pour `CELL` points, la marge du flou
/// (un texel) hors du cadre.
fn stretched(image: Arc<RenderImage>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
            let texels = image.size(0);
            let spread = Bounds::new(
                point(bounds.origin.x - px(CELL), bounds.origin.y - px(CELL)),
                size(px(texels.width.0 as f32 * CELL), px(texels.height.0 as f32 * CELL)),
            );
            let _ = window.paint_image(bounds, spread, Corners::default(), image, 0, false);
        },
    )
    .absolute()
    .size_full()
}
