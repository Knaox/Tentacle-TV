//! Ce que la page de recherche DEMANDE au moteur : la vue de recherche (`searchView`, titres et
//! personnes) et les épisodes (`searchEpisodesView`), puis les cartes de ces titres
//! (`cardModels`) — les demandes de l'écran Dioxus (`tentacle-screens-fiche/src/search/`).
use serde_json::Value;
use tentacle_client::{
    CardModel, Client, LibraryAnswer, LibraryIntent, MediaItem, OmniboxLine, Refused, SearchQueryAnswer,
    SearchQueryIntent,
};

/// Les titres demandés par groupe (la page « Tout » du web en montre douze).
const GROUP_LIMIT: f64 = 12.0;
/// Les titres d'un onglet (un seul type).
const TAB_LIMIT: f64 = 60.0;
/// Les épisodes de l'onglet « Épisodes ».
const TAB_EPISODE_LIMIT: f64 = 40.0;
/// Les épisodes de la page « Tout » (huit dans le web).
const EPISODE_LIMIT: f64 = 8.0;

/// Une personne trouvée : sa page, son nom, sa photo.
#[derive(Clone, Debug, PartialEq)]
pub struct PersonHit {
    pub id: String,
    pub name: String,
    pub photo: Option<String>,
    /// Ses rôles et son nombre de titres (« Interprétation · 3 titres »).
    pub line: Option<String>,
}

/// Ce que la recherche a trouvé pour `query`, prêt à dessiner.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchFound {
    pub query: String,
    pub movies: Vec<CardModel>,
    pub series: Vec<CardModel>,
    pub collections: Vec<CardModel>,
    pub episodes: Vec<CardModel>,
    pub people: Vec<PersonHit>,
    /// Les nombres de chaque type (`totals` : films, séries, collections, personnes).
    pub totals: [Option<i64>; 4],
    /// Le temps du moteur de recherche, en millisecondes.
    pub took_ms: Option<i64>,
    /// La saisie corrigée (« Résultats pour … »), quand le moteur en a cherché une autre.
    pub correction: Option<String>,
    /// Aucun titre ne contient tous les mots : les plus proches.
    pub partial: bool,
    /// L'index du serveur est prêt (sinon : résultats simplifiés).
    pub ready: bool,
    /// Le meilleur résultat, tout écrit (`TopResultHero`), son décor, s'il est une personne.
    pub top: Option<OmniboxLine>,
    pub top_backdrop: Option<String>,
    pub top_is_person: bool,
    /// La carte du meilleur résultat (remise au lecteur : `arrival::hand_over`).
    pub top_card: Option<CardModel>,
    /// Le groupe qui porte le meilleur résultat en tête (`Movie`, `Series`, `BoxSet`) : sa rangée
    /// de « Tout » ne paraît que s'il a un titre DE PLUS (`response.movies.length > 0` de CEF).
    pub top_type: Option<String>,
    /// Les puces de genres et de studios (`FacetChips`).
    pub facets: Vec<OmniboxLine>,
}

impl SearchFound {
    pub fn is_empty(&self) -> bool {
        self.movies.is_empty()
            && self.series.is_empty()
            && self.collections.is_empty()
            && self.episodes.is_empty()
            && self.people.is_empty()
            && self.top.is_none()
    }
}

pub(super) async fn ask(client: &Client, intent: SearchQueryIntent) -> Result<SearchQueryAnswer, Refused> {
    match client.ask(LibraryIntent::SearchQuery(intent)).await? {
        LibraryAnswer::SearchQuery(answer) => Ok(answer),
        _ => Err(Refused::internal()),
    }
}

/// Les titres d'un groupe de la réponse (`movies`, `series`, `collections` : `[{ item }]`).
fn items_of(page: &Value, group: &str) -> Vec<MediaItem> {
    page.get(group)
        .and_then(Value::as_array)
        .map(|hits| {
            hits.iter()
                .filter_map(|hit| hit.get("item"))
                .filter_map(|item| serde_json::from_value(item.clone()).ok())
                .collect()
        })
        .unwrap_or_default()
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn person_of(person: &Value) -> Option<PersonHit> {
    Some(PersonHit {
        id: text(person, "id")?,
        name: text(person, "name").unwrap_or_default(),
        photo: text(person, "imageUrl"),
        line: {
            let (roles, titles) = tentacle_client::search_labels::person_meta(person);
            let line: Vec<String> = roles.iter().chain(&titles).map(super::palette::rows::said).collect();
            Some(line.join(" · ")).filter(|line| !line.is_empty())
        },
    })
}

fn people_of(page: &Value) -> Vec<PersonHit> {
    page.get("people")
        .and_then(Value::as_array)
        .map(|people| people.iter().filter_map(person_of).collect())
        .unwrap_or_default()
}

pub(super) async fn cards_of(client: &Client, items: Vec<MediaItem>) -> Result<Vec<CardModel>, Refused> {
    crate::ask::card_models(client, items).await
}

/// La recherche entière d'une saisie. Les épisodes sont une demande à part : leur panne ne
/// coûte que leur rangée.
pub async fn search_found(client: Client, query: String, wide: bool) -> Result<SearchFound, Refused> {
    // Un onglet (un seul type) en montre soixante, « Tout » douze par type (`Search.tsx`).
    let (limit, episode_limit) = if wide {
        (TAB_LIMIT, TAB_EPISODE_LIMIT)
    } else {
        (GROUP_LIMIT, EPISODE_LIMIT)
    };
    let view = SearchQueryIntent::SearchPage {
        query: query.clone(),
        limit: Some(limit),
        locale: Some(tentacle_gpui_kit::i18n::current_lang().code().to_owned()),
    };
    let SearchQueryAnswer::SearchPage(lines) = ask(&client, view).await? else {
        return Err(Refused::internal());
    };
    let lines = *lines;
    let page = lines.page;
    let top_item: Option<MediaItem> = page
        .pointer("/top/hit/item")
        .filter(|_| !lines.top_is_person)
        .and_then(|item| serde_json::from_value(item.clone()).ok());
    let (mut movies, mut series, mut collections) = (
        items_of(&page, "movies"),
        items_of(&page, "series"),
        items_of(&page, "collections"),
    );
    // `withTop` (REC-48) : le meilleur résultat EN TÊTE de son groupe — l'onglet « Films 1 » le montre.
    let top_type = top_item.as_ref().map(|item| item.r#type.clone());
    if let Some(item) = top_item {
        match item.r#type.as_str() {
            "Movie" => movies.insert(0, item),
            "Series" => series.insert(0, item),
            "BoxSet" => collections.insert(0, item),
            _ => {}
        }
    }
    // UNE demande de cartes pour les trois groupes, redécoupée d'après leurs tailles.
    let (movie_count, series_count) = (movies.len(), series.len());
    let all: Vec<MediaItem> = movies.into_iter().chain(series).chain(collections).collect();
    let mut cards = cards_of(&client, all).await?;
    let mut rest = cards.split_off(movie_count.min(cards.len()));
    let collections = rest.split_off(series_count.min(rest.len()));
    let top_card = match top_type.as_deref() {
        Some("Movie") => cards.first().cloned(),
        Some("Series") => rest.first().cloned(),
        Some("BoxSet") => collections.first().cloned(),
        _ => None,
    };
    let episodes = SearchQueryIntent::SearchEpisodesView {
        query: query.clone(),
        limit: Some(episode_limit),
    };
    let episodes = match ask(&client, episodes).await {
        Ok(SearchQueryAnswer::SearchEpisodesView(answer)) => {
            let items = answer
                .get("episodes")
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .filter_map(|row| serde_json::from_value(row.clone()).ok())
                        .collect()
                })
                .unwrap_or_default();
            cards_of(&client, items).await.unwrap_or_default()
        }
        _ => Vec::new(),
    };
    Ok(SearchFound {
        query,
        movies: cards,
        series: rest,
        collections,
        episodes,
        // Le meilleur résultat d'abord quand c'est une personne (`withTop` des personnes).
        people: lines
            .top_is_person
            .then(|| page.pointer("/top/hit").and_then(person_of))
            .flatten()
            .into_iter()
            .chain(people_of(&page))
            .collect(),
        totals: ["movies", "series", "collections", "people"].map(|kind| {
            page.get("totals")
                .and_then(|totals| totals.get(kind))
                .and_then(Value::as_i64)
        }),
        took_ms: page.get("tookMs").and_then(Value::as_f64).map(|ms| ms.round() as i64),
        correction: text(&page, "correction"),
        partial: page.get("partial").and_then(Value::as_bool) == Some(true),
        ready: page.get("ready").and_then(Value::as_bool) != Some(false),
        top: lines.top,
        top_backdrop: lines.top_backdrop,
        top_is_person: lines.top_is_person,
        top_card,
        top_type,
        facets: lines.facets,
    })
}

/// Garde la saisie dans les recherches récentes de l'appareil (`recentSearchPush`).
pub async fn remember(client: Client, query: String) {
    let _ = ask(&client, SearchQueryIntent::RecentSearchPush { query }).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_keep_their_page_and_photo() {
        let page = serde_json::json!({ "people": [
            { "id": "p1", "name": "Ada", "imageUrl": "http://x/p1.jpg" },
            { "name": "sans page" },
            { "id": "p2", "name": "Bob", "imageUrl": null },
        ]});
        let people = people_of(&page);
        assert_eq!(people.len(), 2);
        assert_eq!(people[0].photo.as_deref(), Some("http://x/p1.jpg"));
        assert_eq!(people[1].photo, None);
    }

    #[test]
    fn a_group_that_is_missing_is_empty() {
        assert!(items_of(&serde_json::json!({}), "movies").is_empty());
        assert!(people_of(&serde_json::json!({ "people": null })).is_empty());
    }
}
