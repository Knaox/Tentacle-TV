//! Les recherches récentes AVANT la frappe — `search/RecentSearchHistory.tsx` (dans la page, jamais une liste
//! flottante) : « Recherches récentes » et « Tout effacer » (confirmé sur place : un second clic dans les
//! quatre secondes, jamais une fenêtre), puis une rangée par recherche (44 de haut, l'horloge, le texte ; un
//! clic la relance, ✕ l'oublie ; survol `--oc-hover`), puis « Titres récemment recherchés »
//! (`search_recent_tracks.rs`). `max-w-2xl`.

use std::time::{Duration, Instant};

use gpui::{AnyElement, App, Global, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{route, t};

use crate::components::heading;
use crate::data::search_history;
use crate::paths;
use crate::theme as oc;

const CONFIRM: Duration = Duration::from_secs(4);

/// « Tout effacer » armé (le second clic confirme) depuis…
#[derive(Default)]
struct Armed(Option<Instant>);

impl Global for Armed {}

fn armed(cx: &App) -> bool {
    cx.try_global::<Armed>()
        .and_then(|armed| armed.0)
        .is_some_and(|at| at.elapsed() < CONFIRM)
}

/// Une recherche relancée : une page de plus, et en tête de l'historique.
pub fn search(query: &str, cx: &mut App) {
    search_history::remember(query, cx);
    route::navigate(format!("{}?q={}", paths::SEARCH, paths::encode(query)).as_str(), cx);
}

pub(super) fn clear_button(cx: &App) -> AnyElement {
    let p = theme::palette();
    let on = armed(cx);
    let button = div()
        .id("octave-search-clear-all")
        .min_h(px(36.0))
        .flex()
        .items_center()
        .rounded_full()
        .px_3()
        .text_sm()
        .cursor_pointer()
        .child(t!(if on {
            "music:searchHistory.clearConfirm"
        } else {
            "music:searchHistory.clearAll"
        }))
        .on_click(move |_, window, cx| {
            if armed(cx) {
                cx.set_global(Armed(None));
                search_history::clear_all(cx);
            } else {
                cx.set_global(Armed(Some(Instant::now())));
                // Désarmé seul au bout de quatre secondes : la page se redessine alors.
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(CONFIRM).await;
                    cx.update(crate::components::fade::poke);
                })
                .detach();
            }
            window.refresh();
        });
    if on {
        button
            .bg(oc::palette().hover)
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.text_primary)
            .into_any_element()
    } else {
        button
            .text_color(p.text_tertiary)
            .hover(move |style| style.text_color(p.text_primary))
            .into_any_element()
    }
}

/// Les recherches récentes puis les titres récemment recherchés (`gap-6`), ou rien sans historique.
pub fn recent_searches(cx: &mut App) -> Option<AnyElement> {
    let queries = recent_queries(cx);
    let clear = queries.is_none().then(|| clear_button(cx));
    let tracks = super::search_recent_tracks::recent_tracks(clear, cx);
    if queries.is_none() && tracks.is_none() {
        return None;
    }
    Some(
        div()
            .max_w(px(672.0))
            .flex()
            .flex_col()
            .gap_6()
            .children(queries)
            .children(tracks)
            .into_any_element(),
    )
}

/// « Recherches récentes », ou rien sans recherche récente.
fn recent_queries(cx: &mut App) -> Option<AnyElement> {
    let recents = search_history::recents(cx);
    if recents.is_empty() {
        return None;
    }
    let p = theme::palette();
    let hover = oc::palette().hover;
    let rows = recents.into_iter().enumerate().map(|(index, query)| {
        let (run, forget) = (query.clone(), query.clone());
        div()
            .id(SharedString::from(format!("octave-recent-search-{index}")))
            .flex()
            .items_center()
            .gap_1()
            .rounded(oc::RADIUS_NAV)
            .hover(move |style| style.bg(hover))
            .child(
                div()
                    .id(SharedString::from(format!("octave-recent-search-{index}-run")))
                    .min_h(px(44.0))
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .text_sm()
                    .text_color(p.text_primary)
                    .cursor_pointer()
                    .child(icon(Icon::Clock, px(16.0), p.text_tertiary))
                    .child(div().truncate().child(query.clone()))
                    .on_click(move |_, _, cx| search(&run, cx)),
            )
            .child(
                div()
                    .id(SharedString::from(format!("octave-recent-search-{index}-forget")))
                    .mr_1()
                    .size_9()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .tooltip(tentacle_gpui_kit::components::tip(t!(
                        "music:search.forget",
                        query = query
                    )))
                    .child(icon(Icon::X, px(16.0), p.text_tertiary))
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        search_history::forget(&forget, cx);
                    }),
            )
    });
    Some(
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .child(heading(t!("music:search.recentTitle")))
                    .child(clear_button(cx)),
            )
            .child(div().flex().flex_col().children(rows))
            .into_any_element(),
    )
}
