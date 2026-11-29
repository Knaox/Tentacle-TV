//! Les contrôles des réglages : les TUILES de choix (`ChoiceTiles.tsx`, `.ui-tile`) et
//! l'INTERRUPTEUR (`ToggleSwitch.tsx`, `.ctl-switch` : 44 × 24, le pouce de 20 qui glisse).
use gpui::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*, px,
};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon};

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Une tuile de choix : son icône et son libellé, une phrase, un aperçu.
pub struct ChoiceTile {
    pub id: &'static str,
    pub label: SharedString,
    pub hint: Option<SharedString>,
    /// Le mode de lecture n'a pas d'icône (`PlaybackPresetPicker`).
    pub icon: Option<Icon>,
    pub preview: Option<AnyElement>,
}

/// La grille des tuiles (`grid gap-2.5 sm:grid-cols-3`) ; la tuile choisie : lavis d'accent et
/// liseré (`.ui-tile[aria-checked="true"]`).
pub fn choice_tiles(
    group: &'static str,
    value: &str,
    tiles: Vec<ChoiceTile>,
    on_change: impl Fn(&'static str) -> Click,
) -> gpui::Div {
    let p = theme::palette();
    let columns = tiles.len().clamp(1, 3) as u16;
    let mut grid = div().grid().grid_cols(columns).gap(px(10.0));
    for tile in tiles {
        let on = tile.id == value;
        let cell = div()
            .id(SharedString::from(format!("{group}-{}", tile.id)))
            .relative()
            .children(bench::probe(format!("settings.choice.{group}.{}", tile.id)))
            .min_w_0()
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .rounded(theme::RADIUS_XL)
            .cursor_pointer()
            .bg(if on { p.accent_soft } else { p.surface_2 })
            .when(on, |cell| {
                // `box-shadow: inset 0 0 0 1.5px var(--accent)`.
                cell.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(theme::RADIUS_XL)
                        .border(px(1.5))
                        .border_color(p.accent),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .text_size(px(15.0))
                    .line_height(px(20.625))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .children(
                        tile.icon
                            .map(|glyph| icon(glyph, px(18.0), if on { p.accent } else { p.text_tertiary })),
                    )
                    .child(tile.label),
            )
            .children(tile.hint.map(|hint| {
                div()
                    .flex_1()
                    .text_size(px(13.0))
                    .line_height(px(21.125))
                    .text_color(p.text_secondary)
                    .child(hint)
            }))
            .children(tile.preview)
            .on_click(on_change(tile.id));
        grid = grid.child(cell);
    }
    grid
}

/// L'interrupteur des réglages : celui du KIT (`Switch` de `socle` : `.ctl-switch`, le pouce qui
/// glisse en 200 ms, le clavier). `flips` reste pour les appelants (le kit tient son glissement).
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
