//! L'AFFICHE du lecteur : l'image du titre plein cadre, assombrie, et ses mots en bas à gauche — l'attente,
//! la fin, une panne se composent de la même façon, au même endroit que le pied des commandes. Opaque :
//! rien de la vidéo ne paraît dessous.

use gpui::{Div, ElementId, ParentElement, Pixels, SharedString, Size, Styled, Window, div, px, relative};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::hex;

use super::scrim::vertical;
use super::tokens::{INLINE, fg, fg_2, shade};

/// Le fond, sous l'image, et tant qu'elle n'est pas là.
const GROUND: u32 = 0x0B0B0C;
/// Ce qu'un titre prend au plus de la largeur.
const TITLE_SHARE: f32 = 0.72;

/// L'image et ses voiles : `dim` sur tout, puis de plus en plus sombre vers le bas.
pub fn poster(id: impl Into<ElementId>, image: Option<String>, size: Size<Pixels>, dim: f32) -> Div {
    let picture = image.map(|url| {
        div().absolute().inset_0().child(
            ImageBox::new(id, Some(url))
                .display_size(size)
                .placeholder(Placeholder::None)
                .eager(),
        )
    });
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(hex(GROUND))
        .children(picture)
        .child(div().absolute().inset_0().bg(shade(dim)))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(relative(0.72))
                .bg(vertical(shade(0.0), shade(0.92))),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top_0()
                .h(relative(0.24))
                .bg(vertical(shade(0.5), shade(0.0))),
        )
}

/// La colonne des mots, au pied, à `bottom` du bord.
pub fn words(bottom: Pixels) -> Div {
    div()
        .absolute()
        .left(INLINE)
        .right(INLINE)
        .bottom(bottom)
        .flex()
        .flex_col()
        .items_start()
}

/// Le titre en grand, deux lignes au plus : il rapetisse plutôt que de se couper.
pub fn big_title(text: impl Into<SharedString>, size: TitleSize, window: &Window) -> Div {
    let room = window.viewport_size().width * TITLE_SHARE;
    div().child(title(text, size).max_width(room).lines(2).color(fg()))
}

/// La ligne qui le précise.
pub fn line(text: impl Into<SharedString>) -> Div {
    div()
        .max_w(px(900.0))
        .truncate()
        .text_size(px(17.0))
        .line_height(px(24.0))
        .text_color(fg_2())
        .child(text.into())
}
