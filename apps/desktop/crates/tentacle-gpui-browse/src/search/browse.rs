//! LE PARCOURS d'une personne, d'un genre ou d'un studio (`/search?person=…&name=…`,
//! `/search?genre=…`, `/search?studio=…`) — `SearchBrowseView.tsx` : la flèche de retour (vers
//! la recherche à défaut d'historique), l'en-tête (surtitre, nom en grand, nombre de titres et
//! leur ordre), puis la grille de ses titres.
//!
//! Une personne : sa photo (sinon ses initiales) et ses rôles (`personMeta`). Écart : pas de
//! filmographie hors bibliothèque (D-45 : aucune sans extension de demande).
use gpui::{AnyElement, Context, Entity, IntoElement, Render, Window, div, prelude::*, px, size};
use serde_json::Value;
use tentacle_client::{BrowseTarget, CardModel, Client, MediaItem, Refused, SearchQueryAnswer, SearchQueryIntent};
use tentacle_gpui_kit::cards::{CardCaption, CardShape, TitleCard};
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::components::{self, back_button, eyebrow};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{bench, i18n, page, rail, route};

use super::load::{ask, cards_of};
use super::results::cards_grid;
use crate::library::grid;

/// Ce que le parcours montre : son titre, son nombre, ses cartes.
#[derive(Clone, Debug, PartialEq)]
pub struct Browsed {
    title: Option<String>,
    /// La personne : sa photo, et sa ligne (« Acteur · Réalisateur — 12 titres »).
    photo: Option<String>,
    person_line: Option<String>,
    /// La personne chez TMDB, quand la réponse le dit (sa filmographie hors bibliothèque).
    person_tmdb: Option<String>,
    total: i64,
    cards: Vec<CardModel>,
}

async fn browsed(client: Client, target: BrowseTarget) -> Result<Browsed, Refused> {
    let intent = SearchQueryIntent::SearchBrowse { target, limit: None };
    let SearchQueryAnswer::SearchBrowse(page) = ask(&client, intent).await? else {
        return Err(Refused::internal());
    };
    let items: Vec<MediaItem> = page
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|hit| serde_json::from_value(hit.get("item")?.clone()).ok())
        .collect();
    let title = ["/person/name", "/genre", "/studio"]
        .iter()
        .find_map(|pointer| page.pointer(pointer).and_then(Value::as_str).map(str::to_owned));
    let person = page.get("person").filter(|person| person.is_object());
    let photo = person
        .and_then(|person| person.get("imageUrl"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let person_line = person.map(|person| {
        let (meta, tail) = tentacle_client::search_labels::person_meta(person);
        let mut line: Vec<String> = meta.iter().map(super::palette::rows::said).collect();
        line.retain(|part| !part.is_empty());
        let mut line = line.join(" · ");
        if let Some(tail) = tail {
            line = if line.is_empty() {
                super::palette::rows::said(&tail)
            } else {
                format!("{line} — {}", super::palette::rows::said(&tail))
            };
        }
        line
    });
    Ok(Browsed {
        title,
        photo,
        person_line: person_line.filter(|line| !line.is_empty()),
        person_tmdb: person
            .and_then(|person| person.get("tmdbId"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        total: page.get("total").and_then(Value::as_i64).unwrap_or(items.len() as i64),
        cards: cards_of(&client, items).await?,
    })
}

pub struct BrowsePage {
    target: BrowseTarget,
    /// Le nom porté par l'adresse (une personne : avant que la réponse le dise).
    name: String,
    found: Resource<Browsed>,
    cards: Vec<Entity<TitleCard>>,
    shown: Option<Browsed>,
    /// La filmographie HORS bibliothèque d'une personne (sous la sienne, `ExternalSections`).
    external: Entity<super::external::ExternalResults>,
    pane: Pane,
}

impl BrowsePage {
    pub fn new(target: BrowseTarget, name: String, cx: &mut Context<Self>) -> Self {
        let wanted = target.clone();
        let key = QueryKey::new("search.browse", &format!("{target:?}"));
        Self {
            found: Resource::cached(
                cx,
                key,
                crate::reco::FRESH,
                |page: &mut Self| &mut page.found,
                move |client| browsed(client, wanted),
            ),
            target,
            name,
            cards: Vec::new(),
            shown: None,
            external: cx.new(super::external::ExternalResults::new),
            pane: Pane::vertical("search-browse-scroll", &page::scroll(cx), Self::content, cx),
        }
    }
}

impl Render for BrowsePage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.pane.element()
    }
}

impl BrowsePage {
    /// Ce qui défile, porté d'un bloc (`carry::pane`).
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        if self.found.get() != self.shown.as_ref() {
            self.shown = self.found.get().cloned();
            let models = self.shown.as_ref().map(|found| found.cards.clone()).unwrap_or_default();
            self.cards = models
                .into_iter()
                .map(|model| cx.new(|cx| TitleCard::new(model, CardShape::Poster, cx).caption(CardCaption::Search)))
                .collect();
            if let (BrowseTarget::Person { .. }, Some(found)) = (&self.target, &self.shown) {
                let person = tentacle_client::SearchPerson {
                    name: found.title.clone().unwrap_or_else(|| self.name.clone()),
                    tmdb_id: found.person_tmdb.clone(),
                    role: None,
                };
                let library = super::external::twins(&found.cards);
                self.external
                    .update(cx, |external, cx| external.filmography(person, library, 20, cx));
            }
        }
        let person = matches!(self.target, BrowseTarget::Person { .. });
        let (kicker, sorted) = match self.target {
            BrowseTarget::Person { .. } => ("search:filmographyTitle", "search:sortedByYear"),
            BrowseTarget::Genre { .. } => ("search:genre", "search:sortedByRating"),
            BrowseTarget::Studio { .. } => ("search:studio", "search:sortedByRating"),
        };
        let title = self
            .shown
            .as_ref()
            .and_then(|found| found.title.clone())
            .unwrap_or_else(|| self.name.clone());
        let facts = self.shown.as_ref().map(|found| {
            let count = found
                .person_line
                .clone()
                .unwrap_or_else(|| i18n::tr_with("search:countTitles", &[("count", found.total.to_string())]));
            if found.total > 1 {
                format!("{count} · {}", i18n::tr(sorted))
            } else {
                count
            }
        });
        let width = f32::from(rail::page_width(window)) - 96.0;
        let columns = grid::columns(width, f32::from(tentacle_gpui_kit::page::width(window)));
        let card_width = grid::card_width(width, columns);
        let body = match self.found.state() {
            Loadable::Loading => div()
                .flex()
                .gap(px(grid::GAP))
                .children((0..columns).map(|index| {
                    components::skeleton(
                        ("browse-skeleton", index),
                        px(card_width),
                        px(card_width * 1.5),
                        theme::RADIUS_LG,
                    )
                }))
                .into_any_element(),
            Loadable::Failed(_) => components::empty_state(
                i18n::tr_with("search:noResults", &[("query", title.clone())]),
                String::new(),
            )
            .into_any_element(),
            Loadable::Ready(_) => cards_grid(&self.cards, card_width, cx),
        };
        let back = back_button("search.browse.back", false).on_click(|_, _, cx| {
            if !route::back(cx) {
                route::replace("/search", cx);
            }
        });
        let avatar = person.then(|| {
            let initials: String = title
                .split_whitespace()
                .filter_map(|word| word.chars().next())
                .take(2)
                .collect();
            let photo = self.shown.as_ref().and_then(|found| found.photo.clone());
            div()
                .flex_none()
                .size(px(88.0))
                .rounded(px(44.0))
                .overflow_hidden()
                .bg(p.surface_2)
                .flex()
                .items_center()
                .justify_center()
                .text_scale(theme::HEADING_1)
                .text_color(p.text_secondary)
                .child(match photo {
                    Some(url) => ImageBox::new("search-browse-photo", Some(url))
                        .display_size(size(px(88.0), px(88.0)))
                        .rounded(px(44.0))
                        .into_any_element(),
                    None => div().child(initials.to_uppercase()).into_any_element(),
                })
        });
        let content = div()
            .pt(theme::TOPNAV_HEIGHT + px(24.0))
            .px(px(48.0))
            .pb(px(96.0))
            .children(bench::probe("search-browse"))
            .child(div().flex().child(back))
            .child(
                div()
                    .mt(px(20.0))
                    .flex()
                    .items_center()
                    .gap(px(20.0))
                    .children(avatar)
                    .child(
                        div()
                            .min_w_0()
                            .child(eyebrow(i18n::tr(kicker)))
                            .child(
                                div()
                                    .mt(px(6.0))
                                    .truncate()
                                    .text_scale(theme::DISPLAY_2)
                                    .text_color(p.text_primary)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .mt(px(8.0))
                                    .text_size(px(14.0))
                                    .text_color(p.text_secondary)
                                    .child(facts.unwrap_or_else(|| " ".to_owned())),
                            ),
                    ),
            )
            .child(div().mt(px(32.0)).child(body))
            .children(person.then(|| {
                self.external
                    .update(cx, |external, _| external.show(None, None, card_width));
                div().mt(px(8.0)).child(self.external.clone())
            }));
        content.into_any_element()
    }
}
