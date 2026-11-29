//! Les MENUS du lecteur (`.pl-panel.ui-menu`, `playerPanels.css`) : calés au-dessus de la capsule
//! de droite (à 24 px du bord, 80 px du bas), un en-tête (titre Bricolage 15 / 650, la croix),
//! puis des lignes à cocher (`.ui-menu-item.pl-option` : la coche à GAUCHE, à l'accent ; ce qui
//! précise la ligne à droite, discret) et leurs pastilles (`.chip`).
//!
//! Verre allumé (`glass::enabled()`), ces menus sont un verre NATIF SOMBRE quel que soit le thème
//! (`GlassSpec::dark`, posé par `verre`) : leur contenu prend l'encre claire (`menu_palette`, et
//! les encres « sur verre sombre » du kit : intertitre, pastille de survol, filet). Verre coupé :
//! l'habit de la même feuille, aux jetons du thème.

use std::sync::Arc;

use gpui::{
    App, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, Rgba, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface, ink};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, components, icon, motion};

use super::tokens::{CAPS_HEIGHT, EDGE, INLINE, ROW_GAP, tabular_nums};

/// `.pl-panel` : `bottom: 80px` (la marge, la capsule, 10 px).
pub fn panel_bottom() -> Pixels {
    EDGE + CAPS_HEIGHT + ROW_GAP
}

/// Le cadre d'un menu, de `width` points : `.ui-menu` du kit, calé en bas à droite, haut d'au
/// plus la fenêtre moins 170 px (`max-height: calc(100vh - 170px)`).
pub fn panel(width: Pixels, area_height: Pixels) -> GlassSurface {
    dark_menu()
        .absolute()
        .right(INLINE)
        .bottom(panel_bottom())
        .w(width)
        .max_h((area_height - px(132.0)).max(px(120.0)))
        .occlude()
}

/// `.ui-menu` posé sur la vidéo : un verre SOMBRE quel que soit le thème (la référence :
/// `.pl-panel`). Verre allumé, son HABIT est aussi celui du thème sombre : retenu, le rendu
/// retire l'habit et le verre natif paraît ; non retenu (budget, fenêtre sans verre), l'habit
/// sombre garde l'encre claire du contenu lisible — jamais une encre claire sur un fond blanc.
pub(crate) fn dark_menu() -> GlassSurface {
    let menu = components::menu().glass_spec(GlassSpec::surface().radius(16.0).dark());
    if glass_on() {
        let dark = theme::palette_of(theme::ThemeMode::Dark);
        menu.bg(dark.surface_dropdown).text_color(dark.text_primary)
    } else {
        menu
    }
}

/// `.pl-panel__head` : le titre et la croix (`icon-btn btn-sm`, 32 px, glyphe de 16).
pub fn head(title: impl Into<SharedString>, close: Stateful<Div>) -> Div {
    let p = menu_palette();
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .pt(px(4.0))
        .pr(px(4.0))
        .pb(px(2.0))
        .pl(px(10.0))
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(15.0))
                .line_height(px(22.5))
                .font_weight(WEIGHT_650)
                .text_color(p.text_primary)
                .child(title.into()),
        )
        .child(close)
}

/// La palette du CONTENU des menus du lecteur. Sous le verre allumé, le panneau est un verre SOMBRE
/// à encre claire, en thème clair comme en sombre (`clair-verre/etat-panneau-parametres.png`) ;
/// sans verre, celle du thème. La seule porte (`panel.rs`, `episodes.rs`).
pub fn menu_palette() -> &'static theme::Palette {
    if glass_on() {
        theme::palette_of(theme::ThemeMode::Dark)
    } else {
        theme::palette()
    }
}

/// Le verre est-il allumé (système capable ET réglage d'Apparence) ? La porte du kit.
pub(crate) fn glass_on() -> bool {
    glass::enabled()
}

/// La pastille d'une ligne survolée : `--lg-row-highlight` d'un verre sombre (blanc 0,14,
/// `lgMenu.css`) verre allumé, sinon `--fill-soft` du thème.
pub(crate) fn row_highlight() -> Rgba {
    if glass_on() {
        ink::row_highlight_on(true)
    } else {
        menu_palette().fill_soft
    }
}

/// Le filet d'un menu : `--lg-separator` d'un verre sombre, sinon `--border-subtle`.
pub(crate) fn separator() -> Rgba {
    if glass_on() {
        ink::separator_on(true)
    } else {
        menu_palette().border_subtle
    }
}

/// La croix d'un en-tête : le geste se pose sur ce qu'elle rend.
pub fn close_button(id: &'static str) -> Stateful<Div> {
    let p = menu_palette();
    div()
        .id(id)
        .relative()
        .flex_none()
        .size(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(move |style| style.bg(row_highlight()))
        .child(icon(Icon::X, px(16.0), p.text_secondary))
        .children(bench::probe(format!("close.{id}")))
        .tooltip(components::tip(tentacle_gpui_kit::t!("player:close")))
}

/// `.ui-menu-label` d'une section (12 / 600, capitales, interligne 18 : 32 px en tout).
pub fn section_label(title: impl Into<SharedString>) -> Div {
    let label = components::menu_label(title).flex_none().line_height(px(18.0));
    // Sur le verre SOMBRE, l'intertitre clair (`--lg-section-label`), même en thème clair.
    if glass_on() {
        label.text_color(ink::section_label_on(true))
    } else {
        label
    }
}

/// Les lignes d'une section (`space-y-0.5` : 2 px entre deux lignes).
pub fn group() -> Div {
    div().flex_none().flex().flex_col().gap(px(2.0))
}

/// `.pl-panel__scroll` : le corps, qui défile s'il dépasse.
pub fn scroll(id: &'static str) -> Stateful<Div> {
    div().id(id).min_h_0().flex().flex_col().overflow_y_scroll()
}

/// `.ui-menu-item.pl-option` : une ligne à cocher. `body` : son libellé (et ses pastilles) ;
/// `meta` : ce qui la précise, à droite.
pub fn option(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    active: bool,
    body: impl IntoElement,
    meta: Option<SharedString>,
) -> Stateful<Div> {
    let p = menu_palette();
    let rest_ink = if active { p.text_primary } else { p.text_secondary };
    let (hover_bg, hover_ink) = (row_highlight(), p.text_primary);
    let id: ElementId = id.into();
    let key = SharedString::from(format!("option.{id}"));
    // `.ui-menu-item` : fond et encre en fondu de 120 ms (`--duration-menu-out`, `ease`).
    let fade = (theme::DURATION_MENU_OUT, theme::DURATION_MENU_OUT);
    let hover_key = ElementId::NamedChild(Arc::new(id.clone()), "option-hover".into());
    let (level, track) = motion::hover(hover_key, fade, theme::ease_css(), window, cx);
    let (bg, ink) = (
        motion::mix_rgba(Rgba { a: 0.0, ..hover_bg }, hover_bg, level),
        motion::mix_rgba(rest_ink, hover_ink, level),
    );
    let mark = bench::probe(key.to_string());
    let mut row = div()
        .id(id)
        .relative()
        .children(mark)
        .flex_none()
        .w_full()
        .min_h(px(36.0))
        .px(px(10.0))
        .py(px(6.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .rounded(theme::RADIUS_MD)
        .text_size(px(14.0))
        .line_height(px(21.0))
        .text_color(ink)
        .bg(bg)
        .cursor_pointer()
        .on_hover(track)
        // `.pl-option__check` : 16 px, à l'accent ; vide quand la ligne n'est pas choisie.
        .child(
            div()
                .flex_none()
                .w(px(16.0))
                .children(active.then(|| icon(Icon::Check, px(16.0), p.accent))),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .items_center()
                .gap(px(6.0))
                .overflow_hidden()
                .child(body),
        );
    if let Some(meta) = meta {
        row = row.child(
            div()
                .flex_none()
                .text_size(px(12.0))
                .line_height(px(18.0))
                .text_color(p.text_tertiary)
                .font_features(tabular_nums())
                .child(meta),
        );
    }
    row
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChipTone {
    /// `.chip` : neutre (`--fill-soft`).
    Plain,
    /// `.chip-accent`.
    Accent,
    /// `.chip-warning`.
    Warning,
}

/// `.pl-option .chip` : 20 px de haut, 6 px de côté, 11 / 600, rayon 6.
pub fn chip(label: impl Into<SharedString>, tone: ChipTone) -> Div {
    let p = menu_palette();
    let (bg, ink) = match tone {
        ChipTone::Plain => (p.fill_soft, p.text_primary),
        ChipTone::Accent => (p.accent_soft, p.accent),
        ChipTone::Warning => (p.status_warning_bg, p.status_warning_fg),
    };
    div()
        .flex_none()
        .h(px(20.0))
        .px(px(6.0))
        .flex()
        .items_center()
        .rounded(px(6.0))
        .bg(bg)
        .text_color(ink)
        .text_size(px(11.0))
        .line_height(px(11.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .child(label.into())
}

/// Un texte discret dans une ligne (« — SD » : `text-content-quaternary`).
pub fn faint(label: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .text_color(menu_palette().text_quaternary)
        .child(label.into())
}
