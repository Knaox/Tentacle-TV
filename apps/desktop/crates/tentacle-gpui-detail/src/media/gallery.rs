//! « IMAGES » : les décors du film en grand (`.rail` de `.wide`), puis son affiche. Un clic ouvre la
//! visionneuse sur l'image choisie.
use gpui::{Context, Div, SharedString, div, prelude::*, px, size};
use tentacle_client::FicheView;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{bench, i18n, theme};

use super::geometry::{Geometry, PAD_LEFT, PAD_RIGHT};
use super::section::header;
use super::{MediaPage, strip};

/// La hauteur d'une image : un décor y fait 520 de large.
const HEIGHT: f32 = 292.0;
const NARROW_HEIGHT: f32 = 220.0;
const GAP: f32 = 14.0;

pub fn section(page: &MediaPage, view: &FicheView, geometry: &Geometry, cx: &mut Context<MediaPage>) -> Option<Div> {
    if view.gallery.is_empty() {
        return None;
    }
    let p = theme::palette();
    let height = if geometry.narrow() { NARROW_HEIGHT } else { HEIGHT };
    let radius = px(12.0);
    let frames = view.gallery.iter().enumerate().map(|(index, image)| {
        let width = (height * image.aspect as f32).round();
        let id = SharedString::from(format!("detail.image.{index}"));
        div()
            .id(id.clone())
            .relative()
            .children(bench::probe(id))
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(radius)
            .bg(p.surface_2)
            .cursor_pointer()
            .opacity(page.images.alpha(index))
            .hover(|style| style.opacity(0.88))
            .child(
                ImageBox::new(("detail-image", index), Some(image.url.clone()))
                    .display_size(size(px(width), px(height)))
                    .rounded(radius),
            )
            .on_click(cx.listener(move |page, _, window, cx| page.open_viewer_at(index, window, cx)))
    });
    let track = div()
        .id("detail-images")
        .flex()
        .gap(px(GAP))
        .pl(px(PAD_LEFT))
        .pr(px(PAD_RIGHT))
        .horizontal_track()
        .track_scroll(&page.images.scroll)
        .children(frames);
    let track = strip::wire("detail.images", track, MediaPage::IMAGES_STRIP, page, cx);
    Some(
        div()
            .w_full()
            .child(header(i18n::tr("mueDetail:images"), None))
            .child(track),
    )
}
