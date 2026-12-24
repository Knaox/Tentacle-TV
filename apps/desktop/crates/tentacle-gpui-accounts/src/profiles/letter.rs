//! L'initiale d'un portrait sans photo : à l'affiche, presque de toute la hauteur, blanche.
use gpui::{
    AnyElement, Bounds, Div, IntoElement, ParentElement, Pixels, Rgba, SceneZoom, Styled, div, point, px, size,
};
use tentacle_gpui_kit::motion::plane::{Shown, plane};
use tentacle_gpui_kit::theme::{self, TextScale, TextScaleExt};

use super::model::Tile;
use super::portrait::Room;

/// De combien l'initiale se tient au-dessus du milieu, en part de la hauteur.
const LETTER_LIFT: f32 = 0.08;

/// Une capitale de la condensée est large comme la moitié de son corps, un « M » comme les deux tiers.
fn points_in(column: Pixels, height: Pixels) -> Pixels {
    (height * 0.86).min(column * 1.35)
}

/// L'initiale, presque de toute la hauteur ; `column` : la largeur où elle doit tenir.
pub(super) fn initial(tile: &Tile, column: Pixels, height: Pixels) -> Div {
    let letter = tile
        .name
        .trim()
        .chars()
        .next()
        .map_or_else(|| "?".to_owned(), |first| first.to_uppercase().collect());
    let points = points_in(column, height);
    let scale = TextScale {
        size: points,
        line_height: points,
        weight: Some(theme::WEIGHT_EXTRABOLD),
        display: true,
        tracking_em: 0.0,
    };
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .pb(height * LETTER_LIFT)
        .text_scale(scale)
        .text_color(Rgba {
            a: if tile.signed_out { 0.5 } else { 0.92 },
            ..theme::hex(0xFFFFFF)
        })
        .child(theme::title_text(letter))
}

/// L'initiale à sa taille du moment. Elle ne se compose qu'une fois, à sa taille FINALE, et se montre plus petite : la
/// recomposer à chaque image coûterait une image entière.
pub(super) fn shown(tile: &Tile, room: Room) -> AnyElement {
    let Some(opens) = room.opens else {
        return initial(tile, room.column, room.height).into_any_element();
    };
    let small = points_in(room.column, room.height) / points_in(opens.full, room.height);
    let factor = small + (1.0 - small) * opens.part;
    let column = Bounds::new(point(opens.left, px(0.0)), size(opens.width, room.height));
    let middle = point(column.center().x, room.height * (0.5 - LETTER_LIFT / 2.0));
    let zoom = SceneZoom {
        factor,
        offset: point(middle.x * (1.0 - factor), middle.y * (1.0 - factor)),
        clip: column,
        hidden: false,
    };
    let grown = Shown {
        zoom: Some(zoom),
        ..Shown::PLAIN
    };
    let whole = div().absolute().inset_0().child(initial(tile, opens.full, room.height));
    plane(grown, whole).into_any_element()
}
