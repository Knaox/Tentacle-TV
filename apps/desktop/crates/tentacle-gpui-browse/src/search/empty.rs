//! LA RECHERCHE SANS SAISIE : une phrase, les recherches récentes à relancer d'un clic (et « Effacer »),
//! puis les genres les plus fournis de la bibliothèque, en puces — jamais un écran blanc.
//!
//! Écart : un genre relance la recherche sur son nom (la référence ouvre son parcours, `/search?genre=…`).
use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::{Client, Refused, SearchQueryAnswer, SearchQueryIntent};
use tentacle_gpui_kit::components::Chip;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, engine, i18n};

use super::SearchPage;
use super::header::heading;
use super::load::ask;

/// Les recherches récentes de l'appareil (`recentSearchList`).
pub async fn recents(client: Client) -> Result<Vec<String>, Refused> {
    match ask(&client, SearchQueryIntent::RecentSearchList {}).await? {
        SearchQueryAnswer::RecentSearchList(list) => Ok(list),
        _ => Err(Refused::internal()),
    }
}

/// Les genres à proposer (`searchDiscover`) : leur nom et leur nombre de titres.
pub async fn genres(client: Client) -> Result<Vec<(String, i64)>, Refused> {
    let SearchQueryAnswer::SearchDiscover(page) = ask(&client, SearchQueryIntent::SearchDiscover {}).await? else {
        return Err(Refused::internal());
    };
    Ok(page
        .get("genres")
        .and_then(Value::as_array)
        .map(|genres| {
            genres
                .iter()
                .filter_map(|genre| {
                    let name = genre.get("name")?.as_str()?.to_owned();
                    Some((name, genre.get("count").and_then(Value::as_f64).unwrap_or(0.0) as i64))
                })
                .collect()
        })
        .unwrap_or_default())
}

impl SearchPage {
    /// « Effacer » : l'historique de l'appareil se vide.
    fn clear_recents(&mut self, cx: &mut Context<Self>) {
        self.recents.set(Vec::new());
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |_, _| {
            let _ = ask(&client, SearchQueryIntent::RecentSearchClear {}).await;
        })
        .detach();
    }

    pub(super) fn empty_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let recents = self.recents.get().cloned().unwrap_or_default();
        let genres = self.discover.get().cloned().unwrap_or_default();
        let page = cx.entity().downgrade();
        let recent = (!recents.is_empty()).then(|| {
            let chips = recents.into_iter().enumerate().map(|(index, query)| {
                let page = page.clone();
                let typed = query.clone();
                Chip::new(SharedString::from(format!("search.recent.{index}")), query)
                    .icon(Icon::Clock)
                    .on_click(move |_, window, cx| {
                        let typed = typed.clone();
                        let _ = page.update(cx, |page, cx| page.search_for(typed, window, cx));
                    })
            });
            let clear = div()
                .id("search.clearRecent")
                .relative()
                .children(bench::probe("search.clearRecent"))
                .ml(px(14.0))
                .text_size(px(14.0))
                .line_height(px(22.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_tertiary)
                .hover(|style| style.text_color(theme::palette().text_primary))
                .cursor_pointer()
                .on_click(cx.listener(|page, _: &gpui::ClickEvent, _, cx| page.clear_recents(cx)))
                .child(i18n::tr("search:clearRecent"));
            section("search-recent", i18n::tr("search:recent"), Some(clear)).child(row().children(chips))
        });
        let browse = (!genres.is_empty()).then(|| {
            let chips = genres.into_iter().enumerate().map(|(index, (name, count))| {
                let page = page.clone();
                let typed = name.clone();
                Chip::new(SharedString::from(format!("search.genre.{index}")), name)
                    .count(count.max(0) as usize)
                    .on_click(move |_, window, cx| {
                        let typed = typed.clone();
                        let _ = page.update(cx, |page, cx| page.search_for(typed, window, cx));
                    })
            });
            section("search-genres", i18n::tr("search:browseGenres"), None).child(row().children(chips))
        });
        div()
            .mt(px(22.0))
            .relative()
            .children(bench::probe("search-empty-page"))
            .child(
                div()
                    .max_w(px(620.0))
                    .text_size(px(16.5))
                    .line_height(px(25.0))
                    .text_color(p.text_secondary)
                    .child(i18n::tr("mueDiscover:emptyHint")),
            )
            .children(recent)
            .children(browse)
            .into_any_element()
    }
}

fn row() -> Div {
    div().flex().flex_wrap().gap(px(8.0))
}

/// Une section de la page sans saisie : son titre, et un geste à sa suite.
fn section(mark: &'static str, title: String, action: Option<Stateful<Div>>) -> Div {
    div().relative().mt(px(44.0)).children(bench::probe(mark)).child(
        div()
            .mb(px(16.0))
            .flex()
            .items_end()
            .child(heading(title))
            .children(action),
    )
}
