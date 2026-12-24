//! Les deux familles de la vue d'ensemble (`AttentionPanel.tsx`), dans cet ordre : À RÉGLER (jamais
//! masquable), puis RECOMMANDATIONS — et à leur pied « N recommandations masquées », qui les montre
//! en retrait pour les rétablir.
use gpui::{Context, Div, IntoElement, ParentElement, Styled, div, px};
use tentacle_client::{AdminAttention, RecommendationEntry};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::t;

use super::OverviewPage;
use super::entry::{self, Entry};
use crate::kit::{self, Tone};
use crate::pan;

/// L'identifiant d'une entrée tel que le serveur l'écrit (`jellyfinUnreachable`).
pub(super) fn id_of<T: serde::Serialize>(id: &T) -> String {
    serde_json::to_value(id)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Une famille : son titre et son compte, sa phrase, ses entrées un filet entre deux.
fn family(title: String, description: String, count: Option<Div>, rows: Vec<Div>) -> Div {
    pan::pan()
        .pb(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(pan::heading(title))
                .children(count),
        )
        .child(pan::hint(description))
        .child(pan::lines(rows.into_iter().map(IntoElement::into_any_element)))
}

fn recommendation(
    entry: &RecommendationEntry,
    hidden: bool,
    first: bool,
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
        first,
        page,
        cx,
    )
}

/// « À régler », s'il y a de quoi : avant tout le reste.
pub fn blocking(attention: &AdminAttention, page: &OverviewPage, cx: &mut Context<OverviewPage>) -> Option<Div> {
    if attention.blocking.is_empty() {
        return None;
    }
    let rows = attention
        .blocking
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            entry::render(
                Entry {
                    id: id_of(&entry.id),
                    variant: entry.variant.as_deref(),
                    items: &entry.items,
                    blocking: true,
                    hint: None,
                    hidden: false,
                },
                index == 0,
                page,
                cx,
            )
        })
        .collect();
    Some(family(
        t!("adminOverview:blockingTitle"),
        t!("adminOverview:blockingDescription"),
        Some(kit::pill(Tone::Error, attention.blocking.len().to_string(), true)),
        rows,
    ))
}

/// « Recommandations » et, à leur pied, les masquées.
pub fn recommendations(attention: &AdminAttention, page: &OverviewPage, cx: &mut Context<OverviewPage>) -> Option<Div> {
    let hidden_count = attention.hidden.len();
    if attention.recommendations.len() + hidden_count == 0 {
        return None;
    }
    let lead = attention.blocking.is_empty();
    let mut rows: Vec<Div> = attention
        .recommendations
        .iter()
        .enumerate()
        .map(|(index, entry)| recommendation(entry, false, lead && index == 0, page, cx))
        .collect();
    if hidden_count > 0 {
        let toggle = Button::new(
            "admin-hidden-toggle",
            if page.show_hidden {
                t!("adminOverview:hiddenCollapse")
            } else {
                t!("adminOverview:hiddenShow")
            },
        )
        .size(ButtonSize::Small)
        .variant(ButtonVariant::Ghost)
        .on_click(cx.listener(|page, _, _, cx| {
            page.show_hidden = !page.show_hidden;
            cx.notify();
        }));
        rows.push(
            div()
                .py(px(10.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(pan::hint(t!("adminOverview:hiddenCount", count = hidden_count)))
                .child(toggle),
        );
        if page.show_hidden {
            rows.extend(
                attention
                    .hidden
                    .iter()
                    .map(|entry| recommendation(entry, true, false, page, cx)),
            );
        }
    }
    let count = attention.recommendations.len();
    Some(family(
        t!("adminOverview:recommendationsTitle"),
        t!("adminOverview:recommendationsDescription"),
        (count > 0).then(|| kit::pill(Tone::Brand, count.to_string(), true)),
        rows,
    ))
}
