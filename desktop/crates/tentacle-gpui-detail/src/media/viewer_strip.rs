//! La PELLICULE de la visionneuse : les vignettes de la galerie, la courante cerclée, les autres à
//! demi ; un clic montre la sienne (avec son apparition, comme à la souris).
use gpui::{Context, Div, div, prelude::*, px, size};
use tentacle_client::FicheView;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, ThemeMode};

use crate::media::MediaPage;

pub fn strip(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Div> {
    let viewer = page.viewer.as_ref()?;
    let count = view.gallery.len();
    let p = theme::palette_of(ThemeMode::Dark);
    (count > 1).then(|| {
        div()
            .flex()
            .justify_center()
            .px(px(16.0))
            .pt(px(12.0))
            .pb(px(20.0))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .p(px(4.0))
                    .children(view.gallery.iter().enumerate().map(|(index, image)| {
                        let chosen = index == viewer.index;
                        let width = 56.0 * image.aspect as f32;
                        div()
                            .id(("detail.viewer.thumb", index))
                            .flex_none()
                            .rounded(theme::RADIUS_SM)
                            .when(chosen, |thumb| {
                                thumb.border_2().border_color(p.on_media_primary).p(px(2.0))
                            })
                            .when(!chosen, |thumb| thumb.opacity(0.5).hover(|style| style.opacity(0.9)))
                            .cursor_pointer()
                            .child(
                                div().w(px(width)).h(px(56.0)).child(
                                    ImageBox::new(("detail-viewer-thumb", index), Some(image.thumb_url.clone()))
                                        .display_size(size(px(width), px(56.0)))
                                        .rounded(theme::RADIUS_SM),
                                ),
                            )
                            .on_click(cx.listener(move |page, _, _, cx| {
                                if let Some(viewer) = &mut page.viewer {
                                    viewer.show(index, false);
                                    cx.notify();
                                }
                            }))
                    })),
            )
    })
}
