//! Ce que la page de recherche DEMANDE au moteur : tout ce qu'une saisie a trouvé (`searchFound`), en cartes.
use tentacle_client::{
    CardModel, Client, LibraryAnswer, LibraryIntent, MediaItem, OmniboxLine, PersonFound, Refused, SearchQueryAnswer,
    SearchQueryIntent,
};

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

/// La personne du moteur, sa ligne écrite.
fn person_of(person: PersonFound) -> PersonHit {
    let line: Vec<String> = person.meta.iter().map(super::palette::rows::said).collect();
    PersonHit {
        id: person.id,
        name: person.name,
        photo: person.photo,
        line: Some(line.join(" · ")).filter(|line| !line.is_empty()),
    }
}

pub(super) async fn cards_of(client: &Client, items: Vec<MediaItem>) -> Result<Vec<CardModel>, Refused> {
    crate::ask::card_models(client, items).await
}

/// La recherche entière d'une saisie, telle que le moteur la compose (`search::found`) ; `wide` : pour un onglet.
pub async fn search_found(client: Client, query: String, wide: bool) -> Result<SearchFound, Refused> {
    let intent = SearchQueryIntent::SearchFound {
        query,
        wide,
        locale: tentacle_gpui_kit::i18n::current_lang().code().to_owned(),
        image_sizes: crate::ask::ROW_IMAGES,
    };
    let SearchQueryAnswer::SearchFound(found) = ask(&client, intent).await? else {
        return Err(Refused::internal());
    };
    let found = *found;
    Ok(SearchFound {
        query: found.query,
        movies: found.movies,
        series: found.series,
        collections: found.collections,
        episodes: found.episodes,
        people: found.people.into_iter().map(person_of).collect(),
        totals: found.totals.map(|total| total.map(|total| total as i64)),
        took_ms: found.took_ms.map(|ms| ms as i64),
        correction: found.correction,
        partial: found.partial,
        ready: found.ready,
        top: found.top,
        top_backdrop: found.top_backdrop,
        top_is_person: found.top_is_person,
        top_card: found.top_card,
        top_type: found.top_type,
        facets: found.facets,
    })
}

/// Garde la saisie dans les recherches récentes de l'appareil (`recentSearchPush`).
pub async fn remember(client: Client, query: String) {
    let _ = ask(&client, SearchQueryIntent::RecentSearchPush { query }).await;
}
