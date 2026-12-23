//! Un PANNEAU de réglages (`.pan`) : son titre et la portée commune de ses lignes, puis chaque ligne —
//! libellé, portée si elle diffère, la phrase qui dit ce qu'elle fait, son contrôle — et le repli
//! « Avancé ».
use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Titled as _, cap, panel};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t};

use super::line::{line_hint, line_title, line_with};

/// La portée d'un réglage : « Compte », « Cet appareil », « Octave seulement ». Discrète : un signe et un
/// mot ; au survol, ce que cela veut dire.
pub fn scope_badge(scope: &str) -> gpui::Stateful<gpui::Div> {
    let ink = theme::palette().text_tertiary;
    let glyph = match scope {
        "account" => Icon::CloudBold,
        "octave" => Icon::MusicNoteBold,
        _ => Icon::MonitorBold,
    };
    div()
        .id(SharedString::from(format!("scope-{scope}")))
        .title(i18n::tr(&format!("settingsMobile:scope.{scope}A11y")))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(5.0))
        .text_color(ink)
        .text_size(px(12.0))
        .line_height(px(18.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .whitespace_nowrap()
        .child(icon(glyph, px(13.0), ink))
        .child(i18n::tr(&format!("settingsMobile:scope.{scope}")))
}

/// Une ligne de réglage.
#[derive(Default)]
pub struct SettingRow {
    pub id: String,
    pub label: SharedString,
    pub description: SharedString,
    /// Sa portée, quand elle diffère de celle du panneau.
    pub scope: Option<String>,
    /// Où il se règle d'habitude (dans les résultats d'une recherche).
    pub place: Option<SharedString>,
    /// À droite du libellé (un interrupteur, un choix).
    pub trailing: Option<AnyElement>,
    /// Sous la ligne (une liste, un encart).
    pub control: Option<AnyElement>,
    /// Le contrôle dit déjà tout : ni libellé, ni phrase.
    pub bare: bool,
}

fn row(setting: SettingRow, ruled: bool) -> impl IntoElement {
    let edge = theme::palette().border_subtle;
    let head = (!setting.bare).then(|| {
        let hint = (!setting.description.is_empty()).then(|| line_hint(setting.description.clone()));
        let text = div()
            .children(setting.place.map(cap))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(10.0))
                    .child(line_title(setting.label))
                    .children(setting.scope.as_deref().map(scope_badge)),
            )
            .children(hint);
        line_with(text, setting.trailing)
    });
    div()
        .relative()
        .children(bench::probe(format!("settings.item.{}", setting.id)))
        .when(ruled, |row| row.border_t_1().border_color(edge))
        .children(head)
        .children(setting.control)
}

/// Un geste au clic.
pub type Click = Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App)>;

/// Le repli « Avancé » : fermé, il nomme ses réglages ; ouvert, ses lignes suivent.
pub struct Fold {
    pub open: bool,
    pub summary: SharedString,
    pub rows: Vec<SettingRow>,
    pub on_toggle: Click,
}

/// La ligne qui ouvre un repli : son chevron, « Avancé », ce qu'il range.
pub(super) fn fold_head(
    id: impl Into<SharedString>,
    open: bool,
    summary: SharedString,
    on_toggle: Click,
) -> AnyElement {
    let p = theme::palette();
    let id = id.into();
    div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id.to_string()))
        .py(px(12.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .cursor_pointer()
        .text_color(p.text_secondary)
        .hover(move |style| style.text_color(p.text_primary))
        .child(icon(
            if open { Icon::CaretDown } else { Icon::CaretRight },
            px(15.0),
            p.text_tertiary,
        ))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .text_size(px(15.0))
                        .line_height(px(22.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .child(t!("settingsWeb:advanced.title")),
                )
                .children((!open).then(|| line_hint(summary).max_w_full().truncate())),
        )
        .on_click(on_toggle)
        .into_any_element()
}

/// Le titre d'un panneau (16 / 650), sa portée à droite.
pub(crate) fn panel_title(title: impl Into<SharedString>, scope: Option<&str>) -> gpui::Div {
    div()
        .mb(px(6.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .min_w_0()
                .text_size(px(16.0))
                .line_height(px(22.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(theme::palette().text_primary)
                .child(title.into()),
        )
        .children(scope.map(scope_badge))
}

/// Un panneau vide : la surface, sa marge, l'écart d'avec le précédent.
pub(super) fn framed(id: &str) -> gpui::Div {
    panel()
        .relative()
        .children(bench::probe(format!("settings.group.{id}")))
        .mb(px(14.0))
        .px(px(22.0))
        .py(px(20.0))
}

/// Le panneau : son titre (vide : aucun), ce qui l'ouvre (`lead` : un aperçu), ses lignes, son repli.
pub fn group(
    id: &str,
    title: SharedString,
    scope: Option<&str>,
    lead: Option<AnyElement>,
    rows: Vec<SettingRow>,
    fold: Option<Fold>,
) -> impl IntoElement {
    let edge = theme::palette().border_subtle;
    let has_rows = !rows.is_empty();
    let led = lead.is_some();
    let head = (!title.is_empty()).then(|| panel_title(title, scope));
    let mut body: Vec<AnyElement> = rows
        .into_iter()
        .enumerate()
        .map(|(index, setting)| row(setting, index > 0 || led).into_any_element())
        .collect();
    if let Some(fold) = fold {
        let opener = fold_head(format!("settings.fold.{id}"), fold.open, fold.summary, fold.on_toggle);
        body.push(
            div()
                .when(has_rows, |head| head.border_t_1().border_color(edge))
                .child(opener)
                .into_any_element(),
        );
        if fold.open {
            body.extend(
                fold.rows
                    .into_iter()
                    .map(|setting| row(setting, true).into_any_element()),
            );
        }
    }
    // La dernière ligne garde sa marge : le panneau rend la sienne.
    framed(id).pb(px(10.0)).children(head).children(lead).children(body)
}
