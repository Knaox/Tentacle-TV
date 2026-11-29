//! Un GROUPE de réglages et ses lignes (`WideGroup.tsx`, `SettingItem.tsx`, `ScopeBadge.tsx`) : le
//! titre du groupe (18 / 600) et la pastille de sa portée quand toutes ses lignes la partagent ;
//! le panneau (`.ui-panel` : rayon 20, `--surface-1`, `--shadow-edge`) ; chaque ligne : libellé
//! (15 / 600), portée si elle diffère, la phrase qui dit ce qu'il fait (13), son contrôle.
use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t};

use crate::text::tracked_title;

/// La pastille de portée : « Compte » (à la teinte franche), « Cet appareil », « Octave seulement ».
pub fn scope_badge(scope: &str) -> gpui::Stateful<gpui::Div> {
    let p = theme::palette();
    let (bg, ink) = if scope == "account" {
        (p.accent_soft, p.accent)
    } else {
        (p.fill_soft, p.text_secondary)
    };
    let glyph = match scope {
        "account" => Icon::CloudBold,
        "octave" => Icon::MusicNoteBold,
        _ => Icon::MonitorBold,
    };
    // `.chip` : 24 de haut, 8 de marge, rayon 6, 12 / 600, 5 d'écart ; au survol, ce que la portée
    // veut dire (`title={t(`scope.${scope}A11y`)}`, H-6).
    div()
        .id(SharedString::from(format!("scope-{scope}")))
        .title(i18n::tr(&format!("settingsMobile:scope.{scope}A11y")))
        .h(px(24.0))
        .px(px(8.0))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(5.0))
        .rounded(theme::RADIUS_SM)
        .bg(bg)
        .text_color(ink)
        .text_size(px(12.0))
        .line_height(px(12.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .whitespace_nowrap()
        .child(icon(glyph, px(13.0), ink))
        .child(i18n::tr(&format!("settingsMobile:scope.{scope}")))
}

/// Une ligne de réglage.
pub struct SettingRow {
    pub id: String,
    pub label: SharedString,
    pub description: SharedString,
    /// Sa portée, quand elle diffère de celle du groupe.
    pub scope: Option<String>,
    /// À droite du libellé (un interrupteur).
    pub trailing: Option<AnyElement>,
    /// Sous la phrase (des tuiles de choix).
    pub control: Option<AnyElement>,
}

fn row(setting: SettingRow, first: bool) -> impl IntoElement {
    let p = theme::palette();
    div()
        .relative()
        .children(bench::probe(format!("settings.item.{}", setting.id)))
        .px(px(20.0))
        .py(px(16.0))
        .when(!first, |row| row.border_t_1().border_color(p.border_subtle))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_x(px(20.0))
                .gap_y(px(10.0))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(256.0))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_x(px(8.0))
                                .gap_y(px(4.0))
                                .child(
                                    div()
                                        .text_size(px(15.0))
                                        .line_height(px(20.625))
                                        .font_weight(theme::WEIGHT_SEMIBOLD)
                                        .text_color(p.text_primary)
                                        .child(setting.label),
                                )
                                .children(setting.scope.as_deref().map(scope_badge)),
                        )
                        .when(!setting.description.is_empty(), |text| {
                            text.child(
                                div()
                                    .mt(px(4.0))
                                    // `max-w-[62ch]` à 13 px.
                                    .max_w(px(516.5))
                                    .text_size(px(13.0))
                                    .line_height(px(21.125))
                                    .text_color(p.text_secondary)
                                    .child(setting.description.clone()),
                            )
                        }),
                )
                .children(setting.trailing.map(|trailing| div().flex_none().child(trailing))),
        )
        // Sans phrase (`OctaveAppearanceFields` : `mb-2` sous le libellé), le contrôle vient à 8.
        .children(setting.control.map(|control| {
            div()
                .mt(px(if setting.description.is_empty() { 8.0 } else { 14.0 }))
                .child(control)
        }))
}

/// Un geste au clic.
pub type Click = Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App)>;

/// Le repli « Avancé » d'un groupe (`AdvancedFold.tsx`) : fermé, il nomme ses réglages ; ouvert,
/// ses lignes suivent. Ligne de 52 au moins (20 / 12 de marge), chevron de 14 qui tourne d'un quart.
pub struct Fold {
    pub open: bool,
    pub summary: SharedString,
    pub rows: Vec<SettingRow>,
    pub on_toggle: Click,
}

fn fold_row(id: &str, fold: &mut Fold, first: bool) -> impl IntoElement {
    let p = theme::palette();
    let on_toggle = std::mem::replace(&mut fold.on_toggle, Box::new(|_, _, _| {}));
    div()
        .id(SharedString::from(format!("settings-fold-{id}")))
        .relative()
        .children(bench::probe(format!("settings.fold.{id}")))
        .min_h(px(52.0))
        .px(px(20.0))
        .py(px(12.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .when(!first, |row| row.border_t_1().border_color(p.border_subtle))
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_faint))
        .child(icon(
            if fold.open { Icon::CaretDown } else { Icon::CaretRight },
            px(14.0),
            p.text_tertiary,
        ))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(t!("settingsWeb:advanced.title")),
                )
                .children((!fold.open).then(|| {
                    div()
                        .truncate()
                        .text_size(px(13.0))
                        .line_height(px(21.125))
                        .text_color(p.text_tertiary)
                        .child(fold.summary.clone())
                })),
        )
        .on_click(on_toggle)
}

/// Le groupe : son titre, la portée commune, le panneau de ses lignes (et son repli « Avancé »).
pub fn group(
    id: &str,
    title: SharedString,
    scope: Option<&str>,
    rows: Vec<SettingRow>,
    fold: Option<Fold>,
    window: &mut Window,
) -> impl IntoElement {
    let p = theme::palette();
    let has_rows = !rows.is_empty();
    div()
        .relative()
        .children(bench::probe(format!("settings.group.{id}")))
        .mb(px(36.0))
        // Sans titre (les résultats d'une recherche) : le panneau seul.
        .children((!title.is_empty()).then(|| {
            div()
                .mb(px(12.0))
                .px(px(4.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(10.0))
                .gap_y(px(4.0))
                .child(tracked_title(
                    title,
                    theme::HEADING_3,
                    p.text_primary,
                    px(600.0),
                    window,
                ))
                .children(scope.map(scope_badge))
        }))
        .child(
            div()
                .rounded(theme::RADIUS_2XL)
                .bg(p.surface_1)
                .shadow(crate::paint::css_shadow(theme::shadows().shadow_edge))
                .overflow_hidden()
                .children(
                    rows.into_iter()
                        .enumerate()
                        .map(|(index, setting)| row(setting, index == 0).into_any_element()),
                )
                .children(
                    fold.map(|mut fold| {
                        let first = !has_rows;
                        let head = fold_row(id, &mut fold, first).into_any_element();
                        let open = fold.open;
                        std::iter::once(head).chain(
                            fold.rows
                                .into_iter()
                                .filter(move |_| open)
                                .map(|setting| row(setting, false).into_any_element()),
                        )
                    })
                    .into_iter()
                    .flatten(),
                ),
        )
}
