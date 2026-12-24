//! L'AFFICHE du lecteur : l'image du titre plein cadre, assombrie, et ses mots en bas à gauche — l'attente,
//! la fin, une panne se composent de la même façon, au même endroit que le pied des commandes. Opaque :
//! rien de la vidéo ne paraît dessous.

use gpui::{
    App, Bounds, Corners, Div, ElementId, IntoElement, ParentElement, Pixels, SharedString, Size, Styled, Window,
    canvas, div, prelude::FluentBuilder, px, relative, size,
};
use tentacle_gpui_kit::arrival::Picture;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::hex;

use super::scrim::vertical;
use super::tokens::{INLINE, fg, fg_2, shade};

/// Le fond, sous l'image, et tant qu'elle n'est pas là.
const GROUND: u32 = 0x0B0B0C;
/// Ce qu'un titre prend au plus de la largeur.
const TITLE_SHARE: f32 = 0.72;

/// L'image d'où le film s'est ouvert, déjà décodée : la même, au même endroit, dès la première image.
#[derive(Clone, Default)]
pub struct Here(pub Option<Picture>);

impl std::fmt::Debug for Here {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Here({})", self.0.is_some())
    }
}

impl PartialEq for Here {
    fn eq(&self, other: &Self) -> bool {
        let id = |here: &Self| here.0.as_ref().map(|picture| picture.image.id);
        id(self) == id(other)
    }
}

/// Le fond d'une affiche.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Backdrop {
    /// L'image d'où le film s'ouvre.
    pub here: Here,
    /// Le voyage la peint encore lui-même : ici, l'ombre et les mots seulement.
    pub carried: bool,
    /// L'image que la page de départ montrait : petite, mais déjà là.
    pub near: Option<String>,
    /// Celle du titre, à la taille de l'écran : elle couvre la première dès qu'elle est décodée.
    pub full: Option<String>,
}

impl From<Option<String>> for Backdrop {
    fn from(full: Option<String>) -> Self {
        Self {
            full,
            ..Self::default()
        }
    }
}

/// L'image et ses voiles : `dim` sur tout, puis de plus en plus sombre vers le bas.
pub fn poster(id: impl Into<ElementId>, image: impl Into<Backdrop>, area: Size<Pixels>, dim: f32) -> Div {
    dusk(id, image, area, dim, 1.0)
}

/// La même, à la tombée du jour : `night`, de 0 (l'image en pleine lumière) à 1 (tous ses voiles).
pub fn dusk(id: impl Into<ElementId>, image: impl Into<Backdrop>, area: Size<Pixels>, dim: f32, night: f32) -> Div {
    let Backdrop {
        here,
        carried,
        near,
        full,
    } = image.into();
    let layer = |id: ElementId, url: String| {
        let image = ImageBox::new(id, Some(url)).display_size(area);
        div()
            .absolute()
            .inset_0()
            .child(image.placeholder(Placeholder::None).eager())
    };
    let near = near.filter(|near| Some(near) != full.as_ref());
    let near = near.map(|url| layer("player-poster-near".into(), url));
    let picture = full.map(|url| layer(id.into(), url));
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .when(!carried, |poster| {
            poster
                .bg(hex(GROUND))
                .children(here.0.map(opened_from))
                .children(near)
                .children(picture)
        })
        .child(div().absolute().inset_0().bg(shade(dim * night)))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(relative(0.72))
                .bg(vertical(shade(0.0), shade(0.92 * night))),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top_0()
                .h(relative(0.24))
                .bg(vertical(shade(0.5 * night), shade(0.0))),
        )
}

fn opened_from(picture: Picture) -> impl IntoElement {
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        let pixels = picture.image.size(0).map(|side| side.0 as f32);
        let scale = (f32::from(bounds.size.width) / pixels.width).max(f32::from(bounds.size.height) / pixels.height);
        let whole = Bounds::centered_at(
            bounds.center(),
            size(px(pixels.width * scale), px(pixels.height * scale)),
        );
        let _ = window.paint_image(bounds, whole, Corners::default(), picture.image, 0, false);
    };
    canvas(|_, _, _| (), paint).absolute().size_full()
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
