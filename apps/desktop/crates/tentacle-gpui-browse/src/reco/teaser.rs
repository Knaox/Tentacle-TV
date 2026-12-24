//! L'entrée vers « Affiner » AU MILIEU des rangées (`RecoRefineTeaser.tsx`) : le segment de tête est
//! hors de vue dès qu'on a défilé, et c'est en parcourant les propositions qu'on a envie de les
//! corriger. Posée après la rangée que le moteur désigne (`teaserAfter`). Aplat de surface, aucune
//! animation au repos.
use gpui::{Div, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, page, route};

use super::switch::RECO_REFINE_PATH;

pub fn refine_teaser() -> Div {
    let p = theme::palette();
    div().pl(page::PAD_LEFT).pr(page::PAD_RIGHT).mb(px(56.0)).child(
        div()
            .id("reco.teaser")
            .relative()
            .children(bench::probe("reco.teaser"))
            .flex()
            .items_center()
            .gap(px(18.0))
            .px(px(22.0))
            .py(px(20.0))
            .rounded(px(18.0))
            .bg(p.surface_1)
            .hover(move |style| style.bg(p.surface_2))
            .cursor_pointer()
            .on_click(|_, _, cx| route::replace(RECO_REFINE_PATH, cx))
            .child(
                div()
                    .size(px(48.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(14.0))
                    .bg(p.accent_soft)
                    .child(icon(Icon::Slideshow, px(22.0), p.accent)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(16.0))
                            .line_height(px(24.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(i18n::tr("swipe:teaserTitle")),
                    )
                    .child(
                        div()
                            .mt(px(2.0))
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .text_color(p.text_secondary)
                            .child(i18n::tr("swipe:teaserBody")),
                    ),
            )
            .child(
                Button::new("reco.teaser.cta", i18n::tr("swipe:teaserCta"))
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .icon(Icon::ArrowRight)
                    .on_click(|_, _, cx| route::replace(RECO_REFINE_PATH, cx)),
            ),
    )
}
