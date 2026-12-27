//! LA PAGE DE RECHERCHE d'une saisie : ce qu'elle a trouvé, le meilleur résultat remis à sa place, et les sections
//! qu'elle montre. Une recherche en deux demandes : les titres et les personnes, puis les épisodes, dont la panne ne
//! coûte que leur rangée.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::direct::search_episodes;
use super::omnibox::search_page;
use super::omnibox_lines::{OmniboxLine, SearchPageLines};
use super::search_labels::{SearchText, initials, person_meta};
use super::view::episodes_with_images;
use crate::context::CoreContext;
use crate::discovery::reco_gate::join2;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::remote::card_model::{CardModel, CardOptions};
use crate::library::remote::cards::build_cards;
use crate::library::remote::fetch::Remote;

/// Les titres d'un groupe sous « Tout », et d'un onglet (un seul type).
pub(super) const GROUP_LIMIT: usize = 12;
const TAB_LIMIT: usize = 60;
/// Les épisodes sous « Tout », et de leur onglet.
const EPISODE_LIMIT: usize = 8;
const TAB_EPISODE_LIMIT: usize = 40;

/// Une personne trouvée : sa page, son nom, sa photo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "SearchPersonFound")]
pub struct PersonFound {
    pub id: String,
    pub name: String,
    pub photo: Option<String>,
    pub initials: String,
    /// Ses rôles et son nombre de titres, un texte par morceau.
    pub meta: Vec<SearchText>,
}

/// Ce que la recherche a trouvé, en cartes entières.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SearchFound {
    pub query: String,
    /// Le meilleur résultat est EN TÊTE de son groupe.
    pub movies: Vec<CardModel>,
    pub series: Vec<CardModel>,
    pub collections: Vec<CardModel>,
    pub episodes: Vec<CardModel>,
    pub people: Vec<PersonFound>,
    /// Les nombres de chaque type : films, séries, collections, personnes.
    pub totals: [Option<f64>; 4],
    pub took_ms: Option<f64>,
    /// La saisie corrigée, quand le moteur en a cherché une autre.
    pub correction: Option<String>,
    /// Aucun titre ne contient tous les mots : les plus proches.
    pub partial: bool,
    /// L'index du serveur est prêt (sinon : résultats simplifiés).
    pub ready: bool,
    pub top: Option<OmniboxLine>,
    /// Le décor du meilleur résultat, s'il en a un à lui.
    pub top_backdrop: Option<String>,
    pub top_is_person: bool,
    pub top_card: Option<CardModel>,
    /// Le groupe du meilleur résultat (`Movie`, `Series`, `BoxSet`).
    pub top_type: Option<String>,
    pub facets: Vec<OmniboxLine>,
}

impl SearchFound {
    /// La bibliothèque n'a rien.
    pub fn is_empty(&self) -> bool {
        self.movies.is_empty()
            && self.series.is_empty()
            && self.collections.is_empty()
            && self.episodes.is_empty()
            && self.people.is_empty()
            && self.top.is_none()
    }
}

/// Les titres d'un groupe de la réponse (`[{ item }]`).
fn items_of(page: &Value, group: &str) -> Vec<MediaItem> {
    let hits = page.get(group).and_then(Value::as_array).into_iter().flatten();
    hits.filter_map(|hit| hit.get("item"))
        .filter_map(|item| serde_json::from_value(item.clone()).ok())
        .collect()
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// Une personne sans page ne se montre pas.
fn person_of(person: &Value) -> Option<PersonFound> {
    let name = text(person, "name").unwrap_or_default();
    let (roles, titles) = person_meta(person);
    Some(PersonFound {
        id: text(person, "id")?,
        photo: text(person, "imageUrl"),
        initials: initials(&name),
        meta: roles.into_iter().chain(titles).collect(),
        name,
    })
}

/// Les groupes d'une réponse, le meilleur résultat remis en tête du sien (films, séries, collections). PUR.
fn grouped(page: &Value, top: Option<MediaItem>) -> [Vec<MediaItem>; 3] {
    let mut groups = ["movies", "series", "collections"].map(|group| items_of(page, group));
    let place = top.as_ref().and_then(|item| match item.r#type.as_str() {
        "Movie" => Some(0),
        "Series" => Some(1),
        "BoxSet" => Some(2),
        _ => None,
    });
    if let (Some(at), Some(item)) = (place, top) {
        groups[at].insert(0, item);
    }
    groups
}

/// Les personnes, la première d'abord quand c'est le meilleur résultat. PUR.
fn people_of(page: &Value, top_is_person: bool) -> Vec<PersonFound> {
    let top = page.pointer("/top/hit").filter(|_| top_is_person);
    let rest = page.get("people").and_then(Value::as_array).into_iter().flatten();
    top.into_iter().chain(rest).filter_map(person_of).collect()
}

/// La recherche entière d'une saisie ; `wide` : un onglet (un seul type), qui en montre davantage.
pub async fn search_found(
    context: &CoreContext,
    query: &str,
    wide: bool,
    locale: &str,
    sizes: CardImageSizes,
) -> Result<SearchFound, Refusal> {
    let (limit, episode_limit) = if wide {
        (TAB_LIMIT, TAB_EPISODE_LIMIT)
    } else {
        (GROUP_LIMIT, EPISODE_LIMIT)
    };
    let query = query.trim();
    let (lines, episodes) = join2(
        search_page(context, query, limit, locale),
        search_episodes(context, query, episode_limit),
    )
    .await;
    let SearchPageLines {
        page,
        top,
        top_backdrop,
        top_is_person,
        facets,
    } = lines?;
    let remote = Remote::open(context)?;
    let options = CardOptions {
        image_sizes: Some(sizes),
        ..CardOptions::default()
    };
    let top_item: Option<MediaItem> = (page.pointer("/top/hit/item"))
        .filter(|_| !top_is_person)
        .and_then(|item| serde_json::from_value(item.clone()).ok());
    let top_type = top_item.as_ref().map(|item| item.r#type.clone());
    let [movies, series, collections] = grouped(&page, top_item);
    // UNE demande de cartes pour les trois groupes, redécoupée d'après leurs tailles.
    let (movie_count, series_count) = (movies.len(), series.len());
    let all = movies.into_iter().chain(series).chain(collections).collect();
    let mut movies = build_cards(context, &remote, all, options).await;
    let mut series = movies.split_off(movie_count.min(movies.len()));
    let collections = series.split_off(series_count.min(series.len()));
    let top_card = match top_type.as_deref() {
        Some("Movie") => movies.first().cloned(),
        Some("Series") => series.first().cloned(),
        Some("BoxSet") => collections.first().cloned(),
        _ => None,
    };
    let episodes = match episodes {
        Ok(answer) => {
            let rows = episodes_with_images(&remote, answer);
            let rows = rows
                .get("episodes")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let items = rows
                .into_iter()
                .filter_map(|row| serde_json::from_value(row).ok())
                .collect();
            build_cards(context, &remote, items, options).await
        }
        Err(_) => Vec::new(),
    };
    Ok(SearchFound {
        query: query.to_owned(),
        movies,
        series,
        collections,
        episodes,
        people: people_of(&page, top_is_person),
        totals: ["movies", "series", "collections", "people"]
            .map(|kind| page.pointer(&format!("/totals/{kind}")).and_then(Value::as_f64)),
        took_ms: page.get("tookMs").and_then(Value::as_f64).map(f64::round),
        correction: text(&page, "correction"),
        partial: page.get("partial").and_then(Value::as_bool) == Some(true),
        ready: page.get("ready").and_then(Value::as_bool) != Some(false),
        top,
        top_backdrop,
        top_is_person,
        top_card,
        top_type,
        facets,
    })
}

#[cfg(test)]
#[path = "found_tests.rs"]
mod tests;
