//! LA BANNIÈRE : un `carousel` posé ailleurs qu'en tête d'une page (une feuille, la page d'un hôte, plus bas dans une
//! vue). L'image dans un cadre arrondi, sombre en clair aussi, ses mots au pied ; un tiret par diapositive.
use gpui::{Context, Div, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use tentacle_client::ViewSlide;
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::theme::{self, Scope, TitleSize};

use super::Shown;
use super::layout::Layout;
use crate::pane::Pane;
use crate::{look, media};

const HEIGHT: f32 = 440.0;
const PAD: f32 = 32.0;
const WORDS: f32 = 720.0;

/// Le voile d'une image dont le pied porte des mots : rien en haut, dense en bas (GPUI n'a que deux arrêts : deux
/// calques jointifs, qui portent les coins du cadre).
pub(in crate::nodes) fn foot_veil(clip: CardClip) -> [Div; 2] {
    let stop = |alpha: f32, at: f32| linear_color_stop(theme::scrim_media(alpha), at);
    [
        clip.top(relative(0.45))
            .bg(linear_gradient(180.0, stop(0.0, 0.0), stop(0.22, 1.0))),
        clip.bottom(relative(0.55))
            .bg(linear_gradient(180.0, stop(0.22, 0.0), stop(0.9, 1.0))),
    ]
}

impl Pane {
    pub(in crate::nodes) fn carousel_node(&mut self, key: &str, slides: &[ViewSlide], cx: &mut Context<Self>) -> Div {
        let Some(last) = slides.len().checked_sub(1) else {
            return div();
        };
        let index = self.ui.slide.get(key).copied().unwrap_or(0).min(last);
        let slide = &slides[index];
        let shown = Shown::of_slide(slide);
        let at = Layout {
            height: HEIGHT,
            thumb: 0.0,
            visible: 0,
            strip_top: 0.0,
            foot: PAD,
            title_lines: 2,
            text_lines: 2,
        };
        let clip = CardClip::new(theme::RADIUS_3XL);
        let points = theme::title_at(TitleSize::D1, px(1200.0)).size * 0.8;
        let frame = theme::scoped(Scope::Dark, || {
            let p = theme::palette();
            let image = shown.image.map(|image| {
                media::fill_box(look::id(&format!("{key}/{}", slide.id), "backdrop"), image, cx).rounded(clip.radius())
            });
            let words = self.scene_words(&shown, key, &at, points, px(WORDS), cx);
            let dots = (slides.len() > 1).then(|| {
                div()
                    .absolute()
                    .right(px(PAD))
                    .bottom(px(PAD))
                    .flex()
                    .gap(px(6.0))
                    .children((0..slides.len()).map(|at| {
                        let owner = key.to_owned();
                        div()
                            .id(look::id(key, &format!("dot-{at}")))
                            .h(px(20.0))
                            .flex()
                            .items_center()
                            .cursor_pointer()
                            .child(
                                div()
                                    .w(px(if at == index { 26.0 } else { 14.0 }))
                                    .h(px(4.0))
                                    .rounded(theme::RADIUS_PILL)
                                    .bg(if at == index { p.accent } else { p.on_media_secondary }),
                            )
                            .on_click(cx.listener(move |pane, _, _, cx| {
                                pane.ui.slide.insert(owner.clone(), at);
                                cx.notify();
                            }))
                    }))
            });
            div()
                .relative()
                .w_full()
                .h(px(HEIGHT))
                .rounded(clip.radius())
                .overflow_hidden()
                .bg(p.surface_1)
                .text_color(p.text_primary)
                .child(div().absolute().inset_0().children(image))
                .children(foot_veil(clip))
                .child(
                    div()
                        .absolute()
                        .left(px(PAD))
                        .right(px(PAD))
                        .bottom(px(PAD))
                        .child(words),
                )
                .children(dots)
        });
        div().w_full().child(frame)
    }
}
