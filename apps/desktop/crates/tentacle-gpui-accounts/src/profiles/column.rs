//! UNE COLONNE de « Qui regarde ? » : le portrait d'un profil en pleine hauteur, son nom en bas, et ce
//! qu'il faut savoir avant de l'ouvrir — le code PIN, « Invité », « Profil actuel », bloqué jusqu'à
//! telle heure, déconnecté de cet appareil. Toute la colonne se clique.
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, IntoElement, ParentElement, Pixels, SharedString, Styled, Window, div,
    prelude::*, px,
};
use tentacle_gpui_kit::components::{Title, TitleSize, title};
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::model::Tile;
use super::opening::opening_ring;
use super::portrait::{Room, foot_veil, portrait};

pub struct ColumnProps<'a> {
    pub tile: &'a Tile,
    pub index: usize,
    /// Sa place à cette image : gauche, largeur.
    pub edge: (f32, f32),
    pub room: Room,
    /// Ce que le pied laisse libre sous le nom (la case « Ne plus proposer »).
    pub foot: f32,
    /// Sa séance tarde à s'ouvrir : l'anneau, à la place du cadenas.
    pub opening: bool,
    /// Le choix est fait : la rangée n'écoute plus.
    pub disabled: bool,
}

/// Le texte sous le nom : 15, blanc.
fn small() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_size(px(15.0))
        .line_height(px(20.0))
        .font_weight(theme::WEIGHT_MEDIUM)
}

/// Au-delà, un nom part d'un corps plus petit : il se lit entier plutôt que coupé.
const LONG_NAME: usize = 8;

/// Le nom à l'affiche (D1), sur une ligne ; un prénom composé sur deux.
fn name(tile: &Tile, width: Pixels, window: &Window) -> Title {
    let white = if tile.signed_out { 0.7 } else { 1.0 };
    let full = theme::title(TitleSize::D1, window).size;
    let long = tile.name.chars().count() > LONG_NAME;
    let compound = tile.name.contains([' ', '-']);
    title(tile.name.clone(), TitleSize::D1)
        .points(if long { full * 0.62 } else { full })
        .max_width(width)
        .lines(if compound { 2 } else { 1 })
        .color(theme::hex_alpha(0xFFFFFF, white))
}

/// Le nom et ce qui l'accompagne, au pied du portrait, sur `width` points.
pub fn foot(tile: &Tile, width: Pixels, bottom: f32, opening: bool, window: &Window) -> Div {
    let white = theme::hex(0xFFFFFF);
    let pin = (tile.needs_pin && !tile.locked && !opening).then(|| {
        small()
            .child(icon(Icon::LockFill, px(16.0), white))
            .child(t!("mue:who.pin"))
    });
    let caption = tile.caption.clone().map(|caption| {
        // Bloqué : un rouge clair, lisible sur le voile dans les deux modes.
        let ink = if tile.locked { theme::hex(0xFFB4AB) } else { white };
        // Dans une colonne étroite, « Bloqué jusqu'à 21:40 » passe à la ligne plutôt que d'être coupé.
        div()
            .max_w(width)
            .text_center()
            .text_size(px(15.0))
            .line_height(px(20.0))
            .font_weight(theme::WEIGHT_MEDIUM)
            .text_color(ink)
            .child(caption)
    });
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(bottom))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .text_color(white)
        .child(div().w(width).text_center().child(name(tile, width, window)))
        .child(
            div()
                .min_h(px(20.0))
                .max_w(width)
                .flex()
                .flex_wrap()
                .justify_center()
                .gap_x(px(12.0))
                .children(pin)
                .children(opening.then(opening_ring))
                .children(caption),
        )
}

pub fn profile_column(
    props: ColumnProps<'_>,
    on_pick: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_hover: impl Fn(&bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let ColumnProps {
        tile,
        index,
        edge: (left, width),
        room,
        foot: bottom,
        opening,
        disabled,
    } = props;
    let picture = portrait(tile, room, "column", window, cx);
    div()
        .id(ElementId::Name(SharedString::from(format!("profile-column-{index}"))))
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(left))
        .w(px(width))
        .overflow_hidden()
        .children(bench::probe(format!("profiles.tile.{index}")))
        .when(!disabled, |column| {
            column.cursor_pointer().on_click(on_pick).on_hover(on_hover)
        })
        .child(picture)
        .child(foot_veil())
        .child(foot(tile, room.column - px(20.0), bottom, opening, window))
        .into_any_element()
}
