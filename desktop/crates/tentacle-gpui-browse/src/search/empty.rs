//! LA RECHERCHE SANS SAISIE — `SearchPageEmpty.tsx` : une invitation, les recherches récentes à
//! relancer d'un clic (et « Effacer »), puis les genres les plus fournis de la bibliothèque, en
//! tuiles d'encre (`.ui-tile`, 80 de haut, grille `minmax(180px, 1fr)`) — jamais un écran blanc.
//!
//! Écart : un genre relance la recherche sur son nom (la référence ouvre son parcours,
//! `/search?genre=…` : `SearchBrowseView`, à porter).
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::{Client, Refused, SearchQueryAnswer, SearchQueryIntent};
use tentacle_gpui_kit::components::{Button, ButtonVariant, eyebrow, tile};
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, engine, i18n};

use super::SearchPage;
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

/// Les colonnes de `repeat(auto-fill, minmax(180px, 1fr))` à écart 12 ; chacune prend une part
/// égale de la ligne (`1fr`).
fn genre_columns(width: f32) -> usize {
    (((width + 12.0) / 192.0).floor() as usize).max(1)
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

    pub(super) fn empty_page(&self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let recents = self.recents.get().cloned().unwrap_or_default();
        let genres = self.discover.get().cloned().unwrap_or_default();
        let page = cx.entity().downgrade();
        let recent = (!recents.is_empty()).then(|| {
            let buttons = recents.into_iter().enumerate().map(|(index, query)| {
                let page = page.clone();
                let typed = query.clone();
                Button::new(("search.recent", index), query)
                    .variant(ButtonVariant::Soft)
                    .icon(Icon::Clock)
                    .on_click(move |_, window, cx| {
                        let typed = typed.clone();
                        let _ = page.update(cx, |page, cx| page.search_for(typed, window, cx));
                    })
            });
            div()
                .mt(px(40.0))
                .children(bench::probe("search-recent"))
                .child(
                    div()
                        .mb(px(12.0))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(eyebrow(i18n::tr("search:recent")))
                        .child(
                            Button::new("search.clearRecent", i18n::tr("search:clearRecent"))
                                .variant(ButtonVariant::Ghost)
                                .on_click(cx.listener(|page, _: &gpui::ClickEvent, _, cx| page.clear_recents(cx))),
                        ),
                )
                .child(div().flex().flex_wrap().gap(px(8.0)).children(buttons))
        });
        let columns = genre_columns(width);
        let browse = (!genres.is_empty()).then(|| {
            let tiles: Vec<AnyElement> = genres
                .into_iter()
                .enumerate()
                .map(|(index, (name, count))| {
                    let page = page.clone();
                    let typed = name.clone();
                    tile(SharedString::from(format!("search.genre.{index}")), false)
                        .flex_1()
                        .min_w_0()
                        .h(px(80.0))
                        .p(px(16.0))
                        .flex()
                        .flex_col()
                        .justify_end()
                        .cursor_pointer()
                        .hover(move |style| style.bg(p.surface_3))
                        .on_click(move |_, window, cx| {
                            let typed = typed.clone();
                            let _ = page.update(cx, |page, cx| page.search_for(typed, window, cx));
                        })
                        .child(
                            div()
                                .truncate()
                                .font_family(theme::FONT_DISPLAY)
                                .text_size(px(16.0))
                                .line_height(px(24.0))
                                .font_weight(WEIGHT_SEMIBOLD)
                                .text_color(p.text_primary)
                                .child(name),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .line_height(px(16.0))
                                .text_color(p.text_tertiary)
                                .child(i18n::tr_with("search:countTitles", &[("count", count.to_string())])),
                        )
                        .into_any_element()
                })
                .collect();
            // Des lignes de `columns` tuiles ; la dernière garde des cases vides (une grille).
            let mut tiles = tiles.into_iter().peekable();
            let mut lines = Vec::new();
            while tiles.peek().is_some() {
                let mut line = div().flex().gap(px(12.0));
                for _ in 0..columns {
                    line = match tiles.next() {
                        Some(tile) => line.child(tile),
                        None => line.child(div().flex_1().px(px(16.0))),
                    };
                }
                lines.push(line);
            }
            div()
                .mt(px(40.0))
                .children(bench::probe("search-genres"))
                .child(div().mb(px(12.0)).child(eyebrow(i18n::tr("search:browseGenres"))))
                .child(div().flex().flex_col().gap(px(12.0)).children(lines))
        });
        div()
            .pt(px(40.0))
            .children(bench::probe("search-empty-page"))
            .child(
                div()
                    .text_scale(theme::DISPLAY_3)
                    .text_color(p.text_primary)
                    .child(i18n::tr("search:emptyTitle")),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .max_w(px(560.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(i18n::tr("search:emptyHint")),
            )
            .children(recent)
            .children(browse)
            .into_any_element()
    }
}
