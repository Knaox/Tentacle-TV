//! La marque du rail : le logo, « Octave » à l'encre en police de titre, la signature « TENTACLE » dessous.

use gpui::{Div, ImageSource, Resource, div, img, prelude::*, px, relative};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_SEMIBOLD};

/// La marque : le logo, « Octave » à l'encre en police de titre, la signature « TENTACLE » dessous.
pub fn wordmark() -> Div {
    let p = theme::palette();
    div()
        .flex()
        .min_w_0()
        .items_center()
        .gap_2()
        .child(
            img(ImageSource::Resource(Resource::Embedded(
                Icon::OctaveLogo.path().into(),
            )))
            .size(px(32.0))
            .flex_none(),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(
                    // `.oc-display text-[22px] leading-none` : 760, interlettrage -0,035em (non rendu).
                    div()
                        .font_family(FONT_DISPLAY)
                        .font_weight(gpui::FontWeight(760.0))
                        .text_size(px(22.0))
                        .line_height(relative(1.0))
                        .text_color(p.text_primary)
                        .truncate()
                        .child("Octave"),
                )
                .child(
                    div()
                        .mt_1()
                        .text_size(px(10.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .line_height(relative(1.0))
                        .text_color(p.text_tertiary)
                        .truncate()
                        .child(t!("octaveShell:signature.of").to_uppercase()),
                ),
        )
}
