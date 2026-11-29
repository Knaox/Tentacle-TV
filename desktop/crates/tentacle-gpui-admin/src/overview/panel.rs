//! Les deux familles de la vue d'ensemble (`AttentionPanel.tsx`), dans cet ordre : À RÉGLER (jamais
//! masquable), puis RECOMMANDATIONS — et à leur pied « N recommandations masquées », qui les montre
//! en retrait pour les rétablir.
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AdminAttention, RecommendationEntry};
use tentacle_gpui_kit::{t, theme};

use super::OverviewPage;
use super::entry::{self, Entry};
use crate::kit::{self, Tone};

/// L'identifiant d'une entrée tel que le serveur l'écrit (`jellyfinUnreachable`).
pub(super) fn id_of<T: serde::Serialize>(id: &T) -> String {
    serde_json::to_value(id)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Une liste d'entrées : 16 sous l'en-tête derrière un filet (`mt-4 border-t`), puis séparées d'un
/// filet (`divide-y divide-line-subtle`).
fn divided(rows: Vec<Div>) -> Div {
    let p = theme::palette();
    let list = div()
        .mt(px(16.0))
        .border_t_1()
        .border_color(p.border_subtle)
        .flex()
        .flex_col();
    rows.into_iter().enumerate().fold(list, |list, (index, row)| {
        list.child(row.when(index > 0, |row| row.border_t_1().border_color(p.border_subtle)))
    })
}

/// Le nombre en pastille, sans point (`StatusPill small dot={false}`).
fn count_pill(tone: Tone, count: usize) -> Div {
    let (fill, ink, _) = kit::tone_colors(tone);
    div()
        .h(px(24.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .bg(fill)
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .child(count.to_string())
}

/// L'en-tête d'une famille : titre, pastille, phrase (`AdminSection` avec `badges`).
fn family(title: String, description: String, badge: Option<Div>) -> Div {
    let p = theme::palette();
    kit::section(None, None, true).child(
        div()
            .px(px(20.0))
            .pt(px(20.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().text_scale_heading(p.text_primary).child(title))
                    .children(badge),
            )
            .child(
                div()
                    .mt(px(4.0))
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.text_secondary)
                    .child(description),
            ),
    )
}

trait HeadingExt {
    fn text_scale_heading(self, color: gpui::Rgba) -> Self;
}

impl HeadingExt for Div {
    fn text_scale_heading(self, color: gpui::Rgba) -> Self {
        use tentacle_gpui_kit::theme::TextScaleExt;
        self.text_scale(theme::HEADING_3).text_color(color)
    }
}

fn recommendation(
    entry: &RecommendationEntry,
    hidden: bool,
    page: &OverviewPage,
    cx: &mut Context<OverviewPage>,
) -> Div {
    entry::render(
        Entry {
            id: id_of(&entry.id),
            variant: entry.variant.as_deref(),
            items: &entry.items,
            blocking: false,
            hint: Some(entry.hint),
            hidden,
        },
        page,
        cx,
    )
}

pub fn render(attention: &AdminAttention, page: &OverviewPage, cx: &mut Context<OverviewPage>) -> Vec<Div> {
    let p = theme::palette();
    let mut families = Vec::new();
    if !attention.blocking.is_empty() {
        let rows = attention
            .blocking
            .iter()
            .map(|entry| {
                entry::render(
                    Entry {
                        id: id_of(&entry.id),
                        variant: entry.variant.as_deref(),
                        items: &entry.items,
                        blocking: true,
                        hint: None,
                        hidden: false,
                    },
                    page,
                    cx,
                )
            })
            .collect();
        families.push(
            family(
                t!("adminOverview:blockingTitle"),
                t!("adminOverview:blockingDescription"),
                Some(count_pill(Tone::Error, attention.blocking.len())),
            )
            .child(divided(rows)),
        );
    }
    let hidden_count = attention.hidden.len();
    if attention.recommendations.len() + hidden_count == 0 {
        return families;
    }
    let badge =
        (!attention.recommendations.is_empty()).then(|| count_pill(Tone::Brand, attention.recommendations.len()));
    let rows = attention
        .recommendations
        .iter()
        .map(|entry| recommendation(entry, false, page, cx))
        .collect();
    let mut card = family(
        t!("adminOverview:recommendationsTitle"),
        t!("adminOverview:recommendationsDescription"),
        badge,
    )
    .child(divided(rows));
    if hidden_count > 0 {
        let toggle = div()
            .id("admin-hidden-toggle")
            .min_h(px(48.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .px(px(20.0))
            .py(px(12.0))
            .text_size(px(14.0))
            .cursor_pointer()
            .hover(|style| style.bg(theme::palette().fill_faint))
            .when(!attention.recommendations.is_empty(), |toggle| {
                toggle.border_t_1().border_color(p.border_subtle)
            })
            .child(
                div()
                    .text_color(p.text_tertiary)
                    .child(t!("adminOverview:hiddenCount", count = hidden_count)),
            )
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_secondary)
                    .child(if page.show_hidden {
                        t!("adminOverview:hiddenCollapse")
                    } else {
                        t!("adminOverview:hiddenShow")
                    }),
            )
            .on_click(cx.listener(|page, _, _, cx| {
                page.show_hidden = !page.show_hidden;
                cx.notify();
            }));
        card = card.child(toggle);
        if page.show_hidden {
            let rows = attention
                .hidden
                .iter()
                .map(|entry| recommendation(entry, true, page, cx))
                .collect();
            card = card.child(divided(rows).mt(px(0.0)).bg(p.fill_faint));
        }
    }
    families.push(card);
    families
}
