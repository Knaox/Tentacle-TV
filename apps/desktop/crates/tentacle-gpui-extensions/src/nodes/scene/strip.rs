//! LA BANDE du pied d'une scène : une vignette par diapositive. Un clic la montre, un second l'ouvre.
use gpui::{AnyElement, Context, Div, div, prelude::*, px, size};
use tentacle_client::ViewSlide;
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::wheel::HorizontalTrack;

use super::layout::{Layout, RING, STRIP_GAP};
use crate::pane::Pane;
use crate::{look, media};

const RADIUS: f32 = 12.0;

impl Pane {
    pub(super) fn scene_strip(
        &mut self,
        key: &str,
        slides: &[ViewSlide],
        at: &Layout,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if at.visible == 0 {
            return None;
        }
        let shown = self.ui.slide.get(key).copied().unwrap_or(0).min(slides.len() - 1);
        let thumbs: Vec<_> = slides
            .iter()
            .enumerate()
            .map(|(index, slide)| self.scene_thumb(key, index, slide, index == shown, at.thumb, cx))
            .collect();
        let track = div()
            .id(look::id(key, "strip"))
            .flex()
            .gap(px(STRIP_GAP))
            // La place de l'anneau, que la piste couperait.
            .p(px(RING))
            .m(px(-RING))
            .map(|track| {
                if slides.len() > at.visible {
                    track.horizontal_track().track_scroll(&self.ui.scene_strip)
                } else {
                    track.overflow_x_hidden()
                }
            })
            .children(thumbs);
        Some(
            div()
                .relative()
                .mt(px(at.strip_top))
                .children(bench::probe("ext.scene.strip"))
                .child(track)
                .into_any_element(),
        )
    }

    fn scene_thumb(
        &mut self,
        key: &str,
        index: usize,
        slide: &ViewSlide,
        on: bool,
        width: f32,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let p = theme::palette();
        let height = (width * 9.0 / 16.0).round();
        let scope = format!("{key}/{}", slide.id);
        let picture = slide.backdrop.as_ref().or(slide.poster.as_ref()).map(|image| {
            media::image_box(look::id(&scope, "thumb"), image, size(px(width), px(height)), cx).rounded(px(RADIUS))
        });
        let ring = on.then(|| {
            div()
                .absolute()
                .inset(px(-5.5))
                .rounded(px(RADIUS + 5.5))
                .border(px(2.5))
                .border_color(p.accent)
        });
        let (owner, open) = (key.to_owned(), slide.open.clone());
        div()
            .id(look::id(&scope, "pick"))
            .relative()
            .flex_none()
            .w(px(width))
            .cursor_pointer()
            .when(!on, |thumb| thumb.opacity(0.72).hover(|style| style.opacity(1.0)))
            .children(bench::probe(format!("ext.slide.{index}")))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(height))
                    .rounded(px(RADIUS))
                    .bg(p.surface_2)
                    .children(ring)
                    .children(picture),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(13.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .truncate()
                    .child(slide.title.clone()),
            )
            .on_click(cx.listener(move |pane, _, _, cx| match (on, &open) {
                (true, Some(open)) => pane.act(open, &scope, Default::default(), None, cx),
                (true, None) => {}
                (false, _) => {
                    pane.ui.slide.insert(owner.clone(), index);
                    cx.notify();
                }
            }))
    }
}
