//! Le CHARGEMENT d'une lecture dans la fenêtre PiP (`PipLoadingView.tsx`) — un épisode qui s'y
//! enchaîne : l'image de ce qui arrive sur l'encre de la page, un voile, « Chargement », le titre
//! et la barre de la marque. Opaque : rien de l'image d'avant ne transparaît. Elle s'efface en
//! 320 ms quand l'image de la vidéo arrive (`PIP_LOADING_EXIT_MS`).

use gpui::{Div, Hsla, ParentElement, Pixels, Size, Styled, div, linear_color_stop, linear_gradient, px};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, hex};

use super::overlay::TITLE;
use crate::chrome::loading::loading_bar;
use crate::chrome::tokens::{fg_2, shade};

/// `PIP_LOADING_EXIT_MS`.
pub const EXIT_MS: u64 = 320;

/// La vue, à l'opacité donnée (1 pendant le chargement, puis le fondu de sortie).
pub fn pip_loading(poster: Option<String>, title: &str, size: Size<Pixels>, opacity: f32) -> Div {
    let black = |a: f32| -> Hsla { shade(a).into() };
    let mut view = div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(hex(0x0B0B0C))
        .opacity(opacity);
    if let Some(poster) = poster {
        view = view.child(
            div().absolute().inset_0().child(
                ImageBox::new("pip-loading-poster", Some(poster))
                    .display_size(size)
                    .placeholder(Placeholder::None),
            ),
        );
    }
    // `bg-gradient-to-t from-black/90 via-black/45 to-black/25`.
    let veil = div().absolute().inset_0().bg(linear_gradient(
        0.0,
        linear_color_stop(black(0.9), 0.0),
        linear_color_stop(black(0.25), 1.0),
    ));
    let label = div()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(fg_2())
        .child(t!("player:loading"));
    let name = div()
        .truncate()
        .font_family(theme::title_family(TITLE))
        .text_size(TITLE)
        .line_height(px(21.0))
        .font_weight(theme::WEIGHT_BOLD)
        .text_color(hex(0xFFFFFF))
        .child(theme::title_text(title.to_owned()));
    let footer = div()
        .absolute()
        .left(px(12.0))
        .right(px(12.0))
        .bottom(px(12.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .font_family(theme::FONT_TEXT)
        .child(label)
        .children((!title.is_empty()).then_some(name))
        .child(div().mt(px(4.0)).child(loading_bar()));
    view.child(veil).child(footer)
}
