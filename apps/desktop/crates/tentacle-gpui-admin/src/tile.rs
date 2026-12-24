//! La tuile chiffrée (`stat` de la maquette) : le chiffre à l'affiche, ce qu'il compte, une phrase. Un
//! souci teint le chiffre, rien d'autre. En attente, deux blocs.
use gpui::{Div, ParentElement, Rgba, Styled, div, px};
use tentacle_gpui_kit::components::skeleton;
use tentacle_gpui_kit::theme;

use crate::pan;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TileTone {
    Default,
    Warning,
    Error,
}

fn ink(tone: TileTone) -> Rgba {
    let p = theme::palette();
    match tone {
        TileTone::Default => p.text_primary,
        TileTone::Warning => p.status_warning_fg,
        TileTone::Error => p.status_error_fg,
    }
}

/// `value` : un chiffre, ou un mot (« 10.11.4 ») ; `None` : un tiret. `width` : la place d'une tuile, où
/// un mot long rapetisse.
pub fn stat_tile(
    id: &'static str,
    label: String,
    value: Option<String>,
    hint: Option<String>,
    tone: TileTone,
    loading: bool,
    width: gpui::Pixels,
) -> Div {
    let tile = pan::pan().h_full().min_h(px(136.0)).min_w_0();
    if loading {
        return tile
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(skeleton((id, 0usize), px(56.0), px(46.0), theme::RADIUS_MD))
            .child(skeleton((id, 1usize), px(104.0), px(14.0), theme::RADIUS_XS));
    }
    let value = value.unwrap_or_else(|| "—".to_owned());
    let points = if value.chars().count() <= 3 { 58.0 } else { 36.0 };
    tile.child(
        div().h(px(56.0)).flex().items_end().child(
            pan::big(value, points)
                .color(ink(tone))
                .max_width(width - pan::SIDE * 2.0),
        ),
    )
    .child(pan::name(label).mt(px(4.0)))
    .children(hint.map(pan::hint))
}

/// Un état en deux lignes : son nom et son étiquette, puis une phrase.
pub fn state_tile(name: String, tag: Option<Div>, phrase: Option<String>) -> Div {
    pan::pan()
        .h_full()
        .min_w_0()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(pan::heading(name).truncate())
                .children(tag),
        )
        .child(pan::hint(phrase.unwrap_or_else(|| "—".to_owned())).mt(px(4.0)))
}
