//! Le détail de la compatibilité (`CompatFeatureTable.tsx`, page Jellyfin seulement) : chaque
//! fonctionnalité de Tentacle sur la version installée, sur VOTRE serveur (les sondes) et sur la
//! dernière publiée, groupée par zone. Replié : seules les lignes À SURVEILLER ; « Voir les N
//! fonctionnalités » déplie le tableau entier. Le moteur trie, nomme les zones et juge
//! (`admin.compatView` → `groups`, `flagged`).
use gpui::{
    App, ClickEvent, Div, FontWeight, InteractiveElement, ParentElement, Rgba, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder, px,
};
use tentacle_client::{AdminCompatGroup, AdminCompatRow, AdminCompatView};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::compat::say;

/// Largeur d'une colonne d'état (installée, votre serveur, dernière).
const STATE_COLUMN: f32 = 170.0;

/// Le mot, le ton et le picto d'une cellule (`CELL` de la référence).
fn cell(state: &str) -> (&'static str, Rgba, Icon) {
    let p = theme::palette();
    match state {
        "ok" => ("featureOk", p.status_success_fg, Icon::CheckCircle),
        "partial" => ("featurePartial", p.status_warning_fg, Icon::Warning),
        "fail" => ("featureFail", p.status_error_fg, Icon::XCircle),
        "unsupported" => ("featureUnsupported", p.status_warning_fg, Icon::Warning),
        "untested" => ("featureUntested", p.text_tertiary, Icon::CircleDashed),
        _ => ("featureNotApplicable", p.text_quaternary, Icon::MinusCircle),
    }
}

fn state_text(text: String, color: Rgba, glyph: Icon) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .child(icon(glyph, px(14.0), color))
        .child(text)
}

fn state_cell(state: &str) -> Div {
    let (key, color, glyph) = cell(state);
    state_text(t!(&format!("adminJellyfin:{key}")), color, glyph)
}

/// « Sur votre serveur » : ce que les sondes ont trouvé (les capacités absentes, nommées dessous).
fn probe_cell(row: &AdminCompatRow) -> Div {
    let p = theme::palette();
    match row.probe.as_str() {
        "n/a" => state_cell("n/a"),
        "present" => state_text(t!("adminJellyfin:probePresent"), p.status_success_fg, Icon::CheckCircle),
        "missing" => div()
            .child(state_text(
                t!("adminJellyfin:probeMissing"),
                p.status_warning_fg,
                Icon::XCircle,
            ))
            .when(!row.probe_missing.is_empty(), |cell| {
                cell.child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(11.0))
                        .text_color(p.text_tertiary)
                        .child(row.probe_missing.join(", ")),
                )
            }),
        _ => div()
            .text_size(px(12.0))
            .text_color(p.text_quaternary)
            .child(t!("adminJellyfin:probeNone")),
    }
}

fn column(content: Div) -> Div {
    div().w(px(STATE_COLUMN)).flex_none().pr(px(16.0)).child(content)
}

fn name(row: &AdminCompatRow) -> Div {
    let p = theme::palette();
    div()
        .flex_1()
        .min_w_0()
        .pr(px(16.0))
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_primary)
                .child(row.label.clone()),
        )
        .children(row.since.clone().map(|version| {
            div()
                .text_size(px(12.0))
                .text_color(p.accent)
                .child(t!("adminJellyfin:featureSince", version = version))
        }))
        .children(row.note.clone().map(|note| {
            div()
                .mt(px(2.0))
                .text_size(px(12.0))
                .line_height(px(19.5))
                .text_color(p.text_tertiary)
                .child(note)
        }))
}

/// Les zones, un tableau : l'en-tête des colonnes, puis chaque zone et ses lignes.
fn groups(view: &AdminCompatView, groups: &[AdminCompatGroup]) -> Div {
    let p = theme::palette();
    let eyebrow = |text: String| crate::kit::eyebrow(text);
    let mut table = div().flex().flex_col().child(
        div()
            .flex()
            .py(px(8.0))
            .border_b_1()
            .border_color(p.border_subtle)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(eyebrow(t!("adminJellyfin:featureColumn"))),
            )
            .child(column(eyebrow(say(&view.head_installed))))
            .child(column(eyebrow(t!("adminJellyfin:serverColumn"))))
            .when(view.show_latest, |head| {
                head.child(column(eyebrow(say(&view.head_latest))))
            }),
    );
    for group in groups {
        table = table.child(
            div()
                .pt(px(16.0))
                .pb(px(4.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_secondary)
                .child(group.area.clone()),
        );
        for row in &group.rows {
            table = table.child(
                div()
                    .flex()
                    .items_start()
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .child(name(row))
                    .child(column(state_cell(&row.installed)))
                    .child(column(probe_cell(row)))
                    .when(view.show_latest, |line| line.child(column(state_cell(&row.latest)))),
            );
        }
    }
    table
}

/// Le bloc entier : « À surveiller » (ou « aucun problème »), puis le dépliant de tout le tableau.
pub(super) fn render(
    view: &AdminCompatView,
    open: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let p = theme::palette();
    if view.groups.is_empty() {
        return div()
            .text_size(px(14.0))
            .text_color(p.text_tertiary)
            .child(t!("adminJellyfin:featuresEmpty"));
    }
    let head = if view.flagged.is_empty() {
        div()
            .text_size(px(14.0))
            .text_color(p.text_secondary)
            .child(t!("adminJellyfin:featuresNoProblem"))
    } else {
        div()
            .child(
                div()
                    .mb(px(4.0))
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child(t!("adminJellyfin:featuresFlagged")),
            )
            .child(groups(view, &view.flagged))
    };
    let toggle = div()
        .id("compat-show-all")
        .mt(px(4.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .py(px(6.0))
        .text_size(px(14.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.accent)
        .cursor_pointer()
        .hover(|style| style.opacity(0.8))
        .child(say(&view.show_all))
        .child(icon(
            if open { Icon::CaretUp } else { Icon::CaretDown },
            px(14.0),
            p.accent,
        ))
        .on_click(on_toggle);
    div().child(head).child(toggle).when(open, |block| {
        block
            .child(
                div()
                    .mt(px(12.0))
                    .mb(px(4.0))
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(t!("adminJellyfin:featuresCaption")),
            )
            .child(groups(view, &view.groups))
    })
}
