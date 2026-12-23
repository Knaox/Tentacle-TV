//! Les contrôles des réglages : les TUILES de choix (un grand choix qui se dit en une phrase) et
//! l'INTERRUPTEUR du kit.
use gpui::{AnyElement, App, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Switch, tile};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon};

use super::line::{line_hint, line_title};

/// Une tuile de choix : son signe, son nom, une phrase.
pub struct ChoiceTile {
    pub id: &'static str,
    pub label: SharedString,
    pub hint: SharedString,
    pub icon: Icon,
}

/// La grille des tuiles, trois de front (deux sur une page étroite) ; la choisie porte le trait vif.
pub fn choice_tiles(
    group: &'static str,
    value: &str,
    tiles: Vec<ChoiceTile>,
    narrow: bool,
    on_pick: impl Fn(&'static str, &mut Window, &mut App) + Clone + 'static,
) -> AnyElement {
    let p = theme::palette();
    let cells = tiles.into_iter().map(|choice| {
        let on = choice.id == value;
        let on_pick = on_pick.clone();
        let (id, ink) = (choice.id, if on { p.accent } else { p.text_secondary });
        tile(SharedString::from(format!("{group}-{id}")), on)
            .relative()
            .children(bench::probe(format!("settings.choice.{group}.{id}")))
            .tab_index(0)
            .min_w_0()
            // Le trait de la choisie prend sur la marge : rien ne bouge.
            .p(px(if on { 13.0 } else { 15.0 }))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .child(icon(choice.icon, px(18.0), ink))
                    .child(line_title(choice.label).min_w_0().truncate()),
            )
            .child(line_hint(choice.hint))
            .on_click(move |_, window, cx| on_pick(id, window, cx))
    });
    div()
        .pb(px(10.0))
        .grid()
        .grid_cols(if narrow { 2 } else { 3 })
        .gap(px(10.0))
        .children(cells)
        .into_any_element()
}

/// L'interrupteur du KIT, avec son repère. `flips` reste pour les appelants (le kit tient son glissement).
pub fn toggle_switch(
    id: impl Into<gpui::SharedString>,
    checked: bool,
    flips: usize,
    on_toggle: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let _ = flips;
    let id = id.into();
    div()
        .relative()
        .children(bench::probe(id.clone()))
        .child(Switch::new(id, checked).on_change(move |on, window, cx| on_toggle(&on, window, cx)))
}
