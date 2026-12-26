//! Ce que la porte rend de l'écran « Rechercher » (`library.*`) : la
//! recherche dans les deux modes (`direct`) et les recherches récentes de
//! l'appareil (`history`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::browse_screen::{self, SearchBrowseScreen, SearchGenre};
use super::direct::{BrowseTarget, search, search_browse, search_discover, search_episodes};
use super::found::{SearchFound, search_found};
use super::history::{clear_recent_searches, push_recent_search, recent_searches, remove_recent_search};
use super::remote_titles::{RemoteTitle, remote_titles};
use super::screen::{SearchScreen, SearchTab, screen};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::cards::image_url::CardImageSizes;

/// Résultats par groupe : le défaut de l'écran, le plafond du serveur.
const DEFAULT_LIMIT: f64 = 6.0;
const MAX_LIMIT: f64 = 120.0;

fn bounded(limit: Option<f64>, default: f64) -> usize {
    let limit = limit
        .filter(|value| value.is_finite() && *value >= 1.0)
        .unwrap_or(default);
    limit.min(MAX_LIMIT) as usize
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum SearchQueryIntent {
    /// Titres, personnes, genres et studios (`SearchResponse`).
    #[serde(rename = "searchQuery")]
    SearchQuery {
        query: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        limit: Option<f64>,
    },
    /// La même réponse, prête à afficher : adresses des affiches et des photos.
    #[serde(rename = "searchView")]
    SearchView {
        query: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        limit: Option<f64>,
    },
    /// Les épisodes prêts à afficher : ceux de `searchEpisodes`, chacun avec sa vignette.
    #[serde(rename = "searchEpisodesView")]
    SearchEpisodesView {
        query: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        limit: Option<f64>,
    },
    /// Les épisodes (`SearchEpisodesResponse`).
    #[serde(rename = "searchEpisodes")]
    SearchEpisodes {
        query: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        limit: Option<f64>,
    },
    /// Une personne, un genre, un studio parcourus (`SearchBrowseResponse`).
    #[serde(rename = "searchBrowse")]
    SearchBrowse {
        target: BrowseTarget,
        #[serde(default)]
        #[ts(optional = nullable)]
        limit: Option<f64>,
    },
    /// Les titres hors bibliothèque d'une saisie (en direct : Jellyfin demande à TMDB).
    #[serde(rename = "searchRemoteTitles")]
    SearchRemoteTitles { query: String },
    /// Les genres de la barre vide (`SearchDiscoverResponse`).
    #[serde(rename = "searchDiscover")]
    SearchDiscover {},
    /// Les recherches récentes de l'appareil.
    #[serde(rename = "recentSearchList")]
    RecentSearchList {},
    #[serde(rename = "recentSearchPush")]
    RecentSearchPush { query: String },
    #[serde(rename = "recentSearchRemove")]
    RecentSearchRemove { query: String },
    #[serde(rename = "recentSearchClear")]
    RecentSearchClear {},
    /// Ce que la palette de recherche propose pour une saisie (`omniboxModel.ts`).
    #[serde(rename = "searchOmnibox")]
    SearchOmnibox { query: String },
    /// La palette PRÊTE À DESSINER : les options et ce que chacune écrit (`omnibox_lines`).
    #[serde(rename = "searchPalette")]
    SearchPalette {
        query: String,
        #[serde(default)]
        locale: Option<String>,
        /// Le nom d'une section hors bibliothèque quand l'extension n'en donne pas (`externalFallback`).
        #[serde(default)]
        #[ts(optional)]
        external_label: Option<String>,
    },
    /// La page de recherche et ce qu'elle écrit (meilleur résultat, puces).
    #[serde(rename = "searchPage")]
    SearchPage {
        query: String,
        limit: Option<f64>,
        #[serde(default)]
        locale: Option<String>,
    },
    /// Tout ce que la page de recherche montre d'une saisie, en cartes ; `wide` : pour un onglet.
    #[serde(rename = "searchFound")]
    SearchFound {
        query: String,
        wide: bool,
        locale: String,
        image_sizes: CardImageSizes,
    },
    /// Les genres de la bibliothèque, chacun l'image d'un de ses titres.
    #[serde(rename = "searchGenres")]
    SearchGenres { image_sizes: CardImageSizes },
    /// Tous les titres d'un genre, d'un studio, en tuiles.
    #[serde(rename = "searchBrowseScreen")]
    SearchBrowseScreen {
        target: BrowseTarget,
        image_sizes: CardImageSizes,
    },
    /// La même, composée pour un téléphone : le meilleur résultat, les sections, les onglets, en tuiles.
    #[serde(rename = "searchScreen")]
    SearchScreen {
        query: String,
        tab: SearchTab,
        locale: String,
        image_sizes: CardImageSizes,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum SearchQueryAnswer {
    #[serde(rename = "searchQuery")]
    SearchQuery(#[ts(type = "unknown")] Value),
    #[serde(rename = "searchView")]
    SearchView(#[ts(type = "unknown")] Value),
    #[serde(rename = "searchEpisodes")]
    SearchEpisodes(#[ts(type = "unknown")] Value),
    #[serde(rename = "searchEpisodesView")]
    SearchEpisodesView(#[ts(type = "unknown")] Value),
    #[serde(rename = "searchBrowse")]
    SearchBrowse(#[ts(type = "unknown")] Value),
    #[serde(rename = "searchDiscover")]
    SearchDiscover(#[ts(type = "unknown")] Value),
    #[serde(rename = "searchRemoteTitles")]
    SearchRemoteTitles(Vec<RemoteTitle>),
    #[serde(rename = "recentSearchList")]
    RecentSearchList(Vec<String>),
    #[serde(rename = "recentSearchPush")]
    RecentSearchPush(Vec<String>),
    #[serde(rename = "recentSearchRemove")]
    RecentSearchRemove(Vec<String>),
    #[serde(rename = "recentSearchClear")]
    RecentSearchClear(Vec<String>),
    #[serde(rename = "searchOmnibox")]
    SearchOmnibox(super::omnibox::OmniboxView),
    #[serde(rename = "searchPalette")]
    SearchPalette(Box<super::omnibox_lines::OmniboxPalette>),
    #[serde(rename = "searchPage")]
    SearchPage(Box<super::omnibox_lines::SearchPageLines>),
    #[serde(rename = "searchFound")]
    SearchFound(Box<SearchFound>),
    #[serde(rename = "searchScreen")]
    SearchScreen(Box<SearchScreen>),
    #[serde(rename = "searchGenres")]
    SearchGenres(Vec<SearchGenre>),
    #[serde(rename = "searchBrowseScreen")]
    SearchBrowseScreen(SearchBrowseScreen),
}

pub async fn handle(context: &CoreContext, intent: SearchQueryIntent) -> Result<SearchQueryAnswer, Refusal> {
    use SearchQueryAnswer as A;
    use SearchQueryIntent as I;
    Ok(match intent {
        I::SearchQuery { query, limit } => {
            A::SearchQuery(search(context, &query, bounded(limit, DEFAULT_LIMIT)).await?)
        }
        I::SearchView { query, limit } => {
            A::SearchView(super::view::search_view(context, &query, bounded(limit, DEFAULT_LIMIT)).await?)
        }
        I::SearchEpisodesView { query, limit } => A::SearchEpisodesView(
            super::view::search_episodes_view(context, &query, bounded(limit, DEFAULT_LIMIT)).await?,
        ),
        I::SearchEpisodes { query, limit } => {
            A::SearchEpisodes(search_episodes(context, &query, bounded(limit, DEFAULT_LIMIT)).await?)
        }
        I::SearchBrowse { target, limit } => {
            let mut page = search_browse(context, &target, bounded(limit, MAX_LIMIT)).await?;
            // La personne parcourue a sa photo, comme dans la recherche (`PersonAvatar`).
            if let (BrowseTarget::Person { id }, Some(person)) = (&target, page.get_mut("person"))
                && let Ok(remote) = crate::library::remote::fetch::Remote::open(context)
            {
                if person.get("id").is_none()
                    && let Some(fields) = person.as_object_mut()
                {
                    fields.insert("id".to_owned(), Value::from(id.clone()));
                }
                super::view::with_photo(&remote, person);
            }
            A::SearchBrowse(page)
        }
        I::SearchDiscover {} => A::SearchDiscover(search_discover(context).await?),
        I::SearchRemoteTitles { query } => A::SearchRemoteTitles(remote_titles(context, &query).await?),
        I::RecentSearchList {} => A::RecentSearchList(recent_searches(context).await),
        I::RecentSearchPush { query } => A::RecentSearchPush(push_recent_search(context, &query).await?),
        I::RecentSearchRemove { query } => A::RecentSearchRemove(remove_recent_search(context, &query).await),
        I::RecentSearchClear {} => A::RecentSearchClear(clear_recent_searches(context).await),
        I::SearchOmnibox { query } => A::SearchOmnibox(super::omnibox::omnibox(context, &query).await?),
        I::SearchPalette {
            query,
            locale,
            external_label,
        } => {
            let locale = locale.as_deref().unwrap_or("fr");
            let label = external_label.as_deref().unwrap_or_default();
            A::SearchPalette(Box::new(
                super::omnibox_beyond::palette(context, &query, locale, label).await?,
            ))
        }
        I::SearchPage { query, limit, locale } => {
            let (limit, locale) = (limit.unwrap_or(12.0) as usize, locale.as_deref().unwrap_or("fr"));
            A::SearchPage(Box::new(
                super::omnibox::search_page(context, &query, limit, locale).await?,
            ))
        }
        I::SearchFound {
            query,
            wide,
            locale,
            image_sizes,
        } => A::SearchFound(Box::new(
            search_found(context, &query, wide, &locale, image_sizes).await?,
        )),
        I::SearchGenres { image_sizes } => A::SearchGenres(browse_screen::genres(context, image_sizes).await?),
        I::SearchBrowseScreen { target, image_sizes } => {
            A::SearchBrowseScreen(browse_screen::browse(context, &target, bounded(None, MAX_LIMIT), image_sizes).await?)
        }
        I::SearchScreen {
            query,
            tab,
            locale,
            image_sizes,
        } => {
            let found = search_found(context, &query, tab != SearchTab::All, &locale, image_sizes).await?;
            A::SearchScreen(Box::new(screen(found, tab, image_sizes)))
        }
    })
}
