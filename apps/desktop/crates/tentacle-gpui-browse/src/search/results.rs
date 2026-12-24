//! LES RÉSULTATS sous l'en-tête. « Tout » : la saisie corrigée ou l'avis d'index, le premier en grand et ce
//! qui l'entoure (`top`), les genres et les studios, puis une section par type — sans répéter ce qui est
//! déjà montré en haut ; « Tout voir » ouvre son onglet. Un onglet : la grille de ce seul type.
//!
//! Sous Films et Séries, « Sélectionner » pour supprimer des titres (`deletion_host`).
//! Sous « Tout », « Films » et « Séries » : ce que les extensions trouvent HORS bibliothèque (`external`),
//! après tout le reste — douze titres sous « Tout », son type sous un onglet.
use gpui::{AnyElement, App, Context, Entity, SharedString, WeakEntity, div, prelude::*, px};
use tentacle_client::{CardModel, ExternalKind};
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
pub fn cards_grid(cards: &[Entity<TitleCard>], (width, columns): (f32, usize), cx: &mut App) -> AnyElement {
    grid::seat(cards, columns, cx);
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
            .mb(px(18.0))
            .text_size(px(15.0))
            .line_height(px(22.0))
            .text_color(p.text_secondary)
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

    /// `(la largeur utile, celle d'une affiche, celle d'une vignette d'épisode)`.
    pub(super) fn results(
        &self,
        found: &SearchFound,
        (width, poster, episode): (f32, f32, f32),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let page = cx.entity().downgrade();
        let [movies, series, collections, people] = found.totals;
        let section = |name: &'static str, title: &str, count, see_all, body: AnyElement| {
            div()
                .mt(px(48.0))
                .children(bench::probe(name))
                .child(section_head(name, i18n::tr(title), count, see_all))
                .child(body)
                .into_any_element()
        };
        let posters = (poster, grid::across(width, poster));
        let mut blocks: Vec<AnyElement> = notice(found).into_iter().collect();
        match self.tab {
            SearchTab::All => {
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
                blocks.extend(super::top::top(found, gap, width));
                blocks.extend(super::top::facet_chips(&found.facets));
                // Une section ne répète pas ce que le haut montre déjà.
                let rest = |models: &[CardModel], cards: &[Entity<TitleCard>]| -> Vec<Entity<TitleCard>> {
                    let shown = models.iter().map(|model| super::top::in_top(found, &model.item.id));
                    cards
                        .iter()
                        .zip(shown)
                        .filter(|(_, shown)| !shown)
                        .map(|(card, _)| card.clone())
                        .collect()
                };
                let more_movies = rest(&found.movies, &self.groups.movies);
                if !more_movies.is_empty() {
                    let body = cards_grid(&more_movies, posters, cx);
                    let more = Self::see_all(page.clone(), SearchTab::Movies);
                    blocks.push(section("search-movies", "search:movies", movies, more, body));
                }
                let more_series = rest(&found.series, &self.groups.series);
                if !more_series.is_empty() {
                    let body = cards_grid(&more_series, posters, cx);
                    let more = Self::see_all(page.clone(), SearchTab::Series);
                    blocks.push(section("search-series", "search:series", series, more, body));
                }
                // La seule personne trouvée est déjà en haut.
                if found.people.len() > 1 {
                    let more = Self::see_all(page.clone(), SearchTab::People);
                    let body = people::strip(&found.people);
                    blocks.push(section("search-people-section", "search:people", people, more, body));
                }
                let more_collections = rest(&found.collections, &self.groups.collections);
                if !more_collections.is_empty() {
                    let body = cards_grid(&more_collections, posters, cx);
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
                    let body = cards_grid(&shown, (episode, grid::across(width, episode)), cx);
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
                    SearchTab::Movies => cards_grid(&self.groups.movies, posters, cx),
                    SearchTab::Series => cards_grid(&self.groups.series, posters, cx),
                    SearchTab::Collections => cards_grid(&self.groups.collections, posters, cx),
                    SearchTab::Episodes => {
                        cards_grid(&self.groups.episodes, (episode, grid::across(width, episode)), cx)
                    }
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
        div().children(blocks).into_any_element()
    }
}
