//! LES RÉSULTATS — `SearchResultsView.tsx` : sous « Tout », la saisie corrigée ou l'avis
//! d'index, puis une section par type (titre, nombre, « Tout voir » qui ouvre son onglet) ;
//! sous un onglet, la grille de ce seul type.
//!
//! Sous Films et Séries, « Sélectionner » pour supprimer des titres (`deletion_host`).
//! Sous « Tout », « Films » et « Séries » : ce que les extensions trouvent HORS bibliothèque
//! (`external`), après tout le reste — douze titres sous « Tout », son type sous un onglet.
use gpui::{AnyElement, App, Context, Entity, SharedString, WeakEntity, div, prelude::*, px};
use tentacle_client::ExternalKind;
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{bench, i18n};

use super::external::ALL_TAB_LIMIT;
use super::header::{SearchTab, SeeAll, section_head};
use super::load::SearchFound;
use super::{SearchPage, people};
use crate::library::grid;
use crate::titles::seasons::SeasonTarget;

/// Des cartes en lignes, à leur largeur.
pub fn cards_grid(cards: &[Entity<TitleCard>], width: f32, cx: &mut App) -> AnyElement {
    for card in cards {
        card.update(cx, |card, cx| card.set_width(px(width), cx));
    }
    div()
        .flex()
        .flex_wrap()
        .gap(px(grid::GAP))
        .children(cards.iter().cloned())
        .into_any_element()
}

/// L'avis au-dessus des résultats : « Résultats pour … », les plus proches, l'index en préparation.
fn notice(found: &SearchFound) -> Option<AnyElement> {
    let p = theme::palette();
    let lines: Vec<AnyElement> = [
        found.correction.as_ref().map(|term| {
            div()
                .child(format!("{} ", i18n::tr("search:resultsFor")))
                .child(
                    div()
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(term.clone()),
                )
                .flex()
                .into_any_element()
        }),
        found
            .partial
            .then(|| div().child(i18n::tr("search:partial")).into_any_element()),
        (!found.ready).then(|| div().child(i18n::tr("search:indexing")).into_any_element()),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!lines.is_empty()).then(|| {
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(p.text_tertiary)
            .children(lines)
            .into_any_element()
    })
}

impl SearchPage {
    /// Le geste « Tout voir » d'une section : son onglet.
    fn see_all(page: WeakEntity<Self>, tab: SearchTab) -> SeeAll {
        Some(Box::new(move |cx: &mut App| {
            let _ = page.update(cx, |page, cx| page.set_tab(tab, cx));
        }))
    }

    pub(super) fn results(&self, found: &SearchFound, poster: f32, episode: f32, cx: &mut Context<Self>) -> AnyElement {
        let page = cx.entity().downgrade();
        let [movies, series, collections, people] = found.totals;
        let section = |name: &'static str, title: &str, count, see_all, body: AnyElement| {
            div()
                .mt(px(40.0))
                .children(bench::probe(name))
                .child(section_head(name, i18n::tr(title), count, see_all))
                .child(body)
                .into_any_element()
        };
        let mut blocks: Vec<AnyElement> = notice(found).into_iter().collect();
        match self.tab {
            SearchTab::All => {
                if let Some(line) = &found.top {
                    let gap = found
                        .top_card
                        .as_ref()
                        .and_then(SeasonTarget::of_card)
                        .and_then(|target| Some((*self.gaps.get(&target.key)?, target)))
                        .map(|(count, mut target)| {
                            // Une demande partie : les saisons qui restent se relisent.
                            let page = page.clone();
                            target.on_requested = Some(std::rc::Rc::new(move |cx: &mut App| {
                                let _ = page.update(cx, |page, cx| page.load_gaps(cx));
                            }));
                            (count, target)
                        });
                    let hero = super::top::top_hero(
                        line,
                        found.top_backdrop.clone(),
                        found.top_is_person,
                        found.top_card.clone(),
                        gap,
                    );
                    blocks.push(div().mt(px(16.0)).child(hero).into_any_element());
                }
                blocks.extend(super::top::facet_chips(&found.facets));
                if self.groups.movies.len() > usize::from(found.top_type.as_deref() == Some("Movie")) {
                    let body = cards_grid(&self.groups.movies, poster, cx);
                    let more = Self::see_all(page.clone(), SearchTab::Movies);
                    blocks.push(section("search-movies", "search:movies", movies, more, body));
                }
                if self.groups.series.len() > usize::from(found.top_type.as_deref() == Some("Series")) {
                    let body = cards_grid(&self.groups.series, poster, cx);
                    let more = Self::see_all(page.clone(), SearchTab::Series);
                    blocks.push(section("search-series", "search:series", series, more, body));
                }
                if !found.people.is_empty() {
                    let more = Self::see_all(page.clone(), SearchTab::People);
                    let body = people::strip(&found.people);
                    blocks.push(section("search-people-section", "search:people", people, more, body));
                }
                if self.groups.collections.len() > usize::from(found.top_type.as_deref() == Some("BoxSet")) {
                    let body = cards_grid(&self.groups.collections, poster, cx);
                    blocks.push(section(
                        "search-collections",
                        "search:collections",
                        collections,
                        None,
                        body,
                    ));
                }
                if !self.groups.episodes.is_empty() {
                    let shown: Vec<_> = self.groups.episodes.iter().take(6).cloned().collect();
                    let body = cards_grid(&shown, episode, cx);
                    let more = Self::see_all(page, SearchTab::Episodes);
                    blocks.push(section("search-episodes", "search:episodes", None, more, body));
                }
                self.external
                    .update(cx, |external, _| external.show(None, Some(ALL_TAB_LIMIT), poster));
                blocks.push(self.external.clone().into_any_element());
            }
            tab => {
                // Supprimer des titres : la pastille au-dessus de la grille, les repères en mode sélection.
                if let Some(chip) = crate::deletion::select_chip(self, "search.select", cx) {
                    blocks.push(div().mt(px(16.0)).flex().justify_end().child(chip).into_any_element());
                }
                let selecting = self.deletion.active.then(|| self.deletable_cards()).flatten();
                let body = match tab {
                    _ if selecting.is_some() => {
                        let cards = selecting.unwrap_or_default();
                        for card in cards {
                            card.update(cx, |card, cx| card.set_width(px(poster), cx));
                        }
                        let line = crate::deletion::selectable_line(self, cards, poster, cx);
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(grid::GAP))
                            .children(line)
                            .into_any_element()
                    }
                    SearchTab::Movies => cards_grid(&self.groups.movies, poster, cx),
                    SearchTab::Series => cards_grid(&self.groups.series, poster, cx),
                    SearchTab::Collections => cards_grid(&self.groups.collections, poster, cx),
                    SearchTab::Episodes => cards_grid(&self.groups.episodes, episode, cx),
                    _ => people::strip(&found.people),
                };
                let name = SharedString::from(format!("search-tab-{}", tab.key()));
                blocks.push(
                    div()
                        .mt(px(16.0))
                        .children(bench::probe(name))
                        .child(body)
                        .into_any_element(),
                );
                // Hors bibliothèque, du type de l'onglet — jamais pendant une sélection.
                let kind = match tab {
                    SearchTab::Movies => Some(ExternalKind::Movie),
                    SearchTab::Series => Some(ExternalKind::Series),
                    _ => None,
                };
                if let (Some(kind), false) = (kind, self.deletion.active) {
                    self.external
                        .update(cx, |external, _| external.show(Some(kind), None, poster));
                    blocks.push(self.external.clone().into_any_element());
                }
            }
        }
        div().pt(px(24.0)).children(blocks).into_any_element()
    }
}
