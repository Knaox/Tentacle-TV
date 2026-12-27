//! Ce que la porte rend des cartes DÉJÀ CALCULÉES (`library.*`) : une liste
//! de titres, ou une rangée de l'accueil lue et dessinée d'un seul appel.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::account::{UserList, user_list};
use super::browse_cards::{CardPage, browse_cards};
use super::cards::{CardModel, CardOptions, build_cards};
use super::fetch::Remote;
use super::user_list_view::{UserListPage, UserListShape, user_list_page};
use super::watchlist_upkeep::watchlist_shown;
use super::{home, latest};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::absent::merge::ListPresence;
use crate::library::account::watchlist::parse_watch_stage_filter;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::catalog::browse::BrowseState;
use crate::library::collection::favorites::FavoritesGroupMode;
use crate::library::detail::images::PosterImageMode;
use crate::library::detail::ratings::CardRatingScope;

/// Une rangée de l'accueil que le cœur sait lire seul.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum HomeRowKind {
    Resume,
    NextUp,
    Watched,
    Featured,
    Watchlist,
    Favorites,
    /// Les « Derniers ajouts » d'une bibliothèque (`parentId`).
    Latest,
}

impl HomeRowKind {
    /// La clé de cache de la rangée — celle que `homeUpdate` nomme (`carousel_query_keys`).
    pub fn query_key(self) -> &'static str {
        match self {
            Self::Resume => "resume-items",
            Self::NextUp => "next-up",
            Self::Watched => "watched-items",
            Self::Featured => "featured",
            Self::Watchlist => "watchlist",
            Self::Favorites => "favorites",
            Self::Latest => "latest-items",
        }
    }

    /// Un `homeUpdate` qui nomme ces clés fait-il relire la rangée ?
    pub fn refreshed_by(self, query_keys: &[Vec<String>]) -> bool {
        query_keys
            .iter()
            .any(|key| key.first().map(String::as_str) == Some(self.query_key()))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum CardsIntentRemote {
    /// Les cartes d'une liste de titres déjà en main.
    #[serde(rename = "cardModels")]
    CardModels {
        items: Vec<MediaItem>,
        #[ts(optional = nullable)]
        rating_scope: Option<CardRatingScope>,
        #[ts(optional = nullable)]
        poster_mode: Option<PosterImageMode>,
        /// Les tailles des images : avec elles, les cartes portent leurs adresses.
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    /// Le titre de la bannière d'une bibliothèque (`useRandomLibraryBackdrop`) : tiré au sort parmi
    /// ceux qui ont un fond, sinon le premier des « Derniers ajouts » qui en a un ; `null` : aucun.
    #[serde(rename = "libraryBannerCard")]
    LibraryBannerCard {
        library_id: String,
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    /// Les cartes de titres connus par leur identifiant (une lecture, `Items?Ids=…`), dans l'ordre
    /// demandé ; un identifiant inconnu n'a pas de carte. Les recommandations de « Pour vous ».
    #[serde(rename = "cardsByIds")]
    CardsByIds {
        ids: Vec<String>,
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    /// Une rangée de l'accueil, lue chez Jellyfin et rendue en cartes.
    #[serde(rename = "homeRowCards")]
    HomeRowCards {
        row: HomeRowKind,
        /// La bibliothèque d'une rangée `latest`, et son `CollectionType`.
        #[ts(optional = nullable)]
        parent_id: Option<String>,
        #[ts(optional = nullable)]
        collection_type: Option<String>,
        #[ts(optional = nullable)]
        data_saver: Option<bool>,
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    /// Une page de la grille d'une bibliothèque, d'après l'état de sa barre.
    #[serde(rename = "browseCards")]
    BrowseCards {
        library_id: String,
        state: Box<BrowseState>,
        #[ts(optional = nullable)]
        page_start: Option<i64>,
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    /// Ma liste ou les favoris, ENTIERS, en cartes (leur page).
    #[serde(rename = "userListCards")]
    UserListCards {
        list: UserList,
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    /// Ma liste ou les favoris tels que leur page les montre : filtrés et triés
    /// d'après la barre (`state`) et l'onglet de type (`all`, `Movie`, `Series`).
    #[serde(rename = "userListPage")]
    UserListPage {
        list: UserList,
        state: Box<BrowseState>,
        kind: String,
        /// L'étape de Ma liste : « new », « inProgress », « watched » ; autre : toutes.
        #[ts(optional = nullable)]
        stage: Option<String>,
        /// Mes favoris : le regroupement (« none » par défaut).
        #[serde(default)]
        #[ts(optional)]
        group: Option<FavoritesGroupMode>,
        /// Tous (par défaut), sur le serveur, ou à la demande.
        #[serde(default)]
        #[ts(optional)]
        presence: Option<ListPresence>,
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
}

pub const REFUSAL_ROW_NEEDS_LIBRARY: &str = "library_row_needs_library";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum CardsAnswerRemote {
    #[serde(rename = "cardModels")]
    CardModels(Vec<CardModel>),
    #[serde(rename = "libraryBannerCard")]
    LibraryBannerCard(Option<Box<CardModel>>),
    #[serde(rename = "cardsByIds")]
    CardsByIds(Vec<CardModel>),
    #[serde(rename = "homeRowCards")]
    HomeRowCards(Vec<CardModel>),
    #[serde(rename = "browseCards")]
    BrowseCards(Box<CardPage>),
    #[serde(rename = "userListCards")]
    UserListCards(Vec<CardModel>),
    #[serde(rename = "userListPage")]
    UserListPage(Box<UserListPage>),
}

pub async fn handle(context: &CoreContext, intent: CardsIntentRemote) -> Result<CardsAnswerRemote, Refusal> {
    let remote = Remote::open(context)?;
    Ok(match intent {
        CardsIntentRemote::CardModels {
            items,
            rating_scope,
            poster_mode,
            image_sizes,
        } => {
            let options = CardOptions {
                rating_scope: rating_scope.unwrap_or_default(),
                poster_mode: poster_mode.unwrap_or_default(),
                image_sizes,
            };
            CardsAnswerRemote::CardModels(build_cards(context, &remote, items, options).await)
        }
        CardsIntentRemote::LibraryBannerCard {
            library_id,
            image_sizes,
        } => {
            let items: Vec<MediaItem> = super::banner::banner_item(&remote, &library_id)
                .await?
                .into_iter()
                .collect();
            let options = CardOptions {
                rating_scope: Default::default(),
                poster_mode: Default::default(),
                image_sizes,
            };
            let card = build_cards(context, &remote, items, options).await.into_iter().next();
            CardsAnswerRemote::LibraryBannerCard(card.map(Box::new))
        }
        CardsIntentRemote::CardsByIds { ids, image_sizes } => {
            let items = by_ids(&remote, &ids).await?;
            let options = CardOptions {
                rating_scope: Default::default(),
                poster_mode: Default::default(),
                image_sizes,
            };
            CardsAnswerRemote::CardsByIds(build_cards(context, &remote, items, options).await)
        }
        CardsIntentRemote::HomeRowCards {
            row,
            parent_id,
            collection_type,
            data_saver,
            image_sizes,
        } => {
            let saver = data_saver == Some(true);
            let items = match row {
                HomeRowKind::Resume => home::resume(&remote).await?,
                HomeRowKind::NextUp => home::next_up(&remote, saver).await?,
                HomeRowKind::Watched => home::watched(&remote).await?,
                HomeRowKind::Featured => home::featured(&remote).await?,
                HomeRowKind::Watchlist => watchlist_shown(context, &remote, false).await?,
                HomeRowKind::Favorites => user_list(&remote, UserList::Favorites, false).await?,
                HomeRowKind::Latest => {
                    let parent_id = parent_id
                        .filter(|id| !id.is_empty())
                        .ok_or(Refusal(REFUSAL_ROW_NEEDS_LIBRARY))?;
                    latest::latest(&remote, &parent_id, collection_type.as_deref(), saver).await?
                }
            };
            // Une rangée « Derniers ajouts » montre l'affiche de la SÉRIE d'un épisode ; Ma liste
            // aussi (l'épisode qui reste d'une série, D-50).
            let poster_mode = if matches!(row, HomeRowKind::Latest | HomeRowKind::Watchlist) {
                PosterImageMode::Series
            } else {
                PosterImageMode::default()
            };
            let options = CardOptions {
                image_sizes,
                poster_mode,
                ..CardOptions::default()
            };
            CardsAnswerRemote::HomeRowCards(build_cards(context, &remote, items, options).await)
        }
        CardsIntentRemote::BrowseCards {
            library_id,
            state,
            page_start,
            image_sizes,
        } => {
            let options = CardOptions {
                image_sizes,
                ..CardOptions::default()
            };
            let page = browse_cards(context, &remote, &library_id, &state, page_start, options).await?;
            CardsAnswerRemote::BrowseCards(Box::new(page))
        }
        CardsIntentRemote::UserListCards { list, image_sizes } => {
            let items = match list {
                UserList::Watchlist => watchlist_shown(context, &remote, true).await?,
                UserList::Favorites => user_list(&remote, list, true).await?,
            };
            let options = CardOptions {
                image_sizes,
                poster_mode: PosterImageMode::Series,
                ..CardOptions::default()
            };
            CardsAnswerRemote::UserListCards(build_cards(context, &remote, items, options).await)
        }
        CardsIntentRemote::UserListPage {
            list,
            state,
            kind,
            stage,
            group,
            presence,
            image_sizes,
        } => {
            let options = CardOptions {
                image_sizes,
                poster_mode: PosterImageMode::Series,
                ..CardOptions::default()
            };
            let stage = parse_watch_stage_filter(stage.as_deref());
            let shape = UserListShape {
                kind: &kind,
                stage,
                group: group.unwrap_or_default(),
                presence: presence.unwrap_or_default(),
            };
            let page = user_list_page(context, &remote, list, &state, shape, options).await?;
            CardsAnswerRemote::UserListPage(Box::new(page))
        }
    })
}

/// Les titres de ces identifiants, en une lecture, rangés dans l'ordre demandé.
pub(crate) async fn by_ids(remote: &Remote, ids: &[String]) -> Result<Vec<MediaItem>, Refusal> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let joined = ids.join(",");
    let found = remote
        .items(
            &remote.user_path("Items"),
            &[
                ("Ids", joined.as_str()),
                ("Fields", home::FIELDS),
                ("EnableImageTypes", "Primary,Backdrop,Logo,Thumb"),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await
        .map_err(|error| Refusal(error.code()))?;
    Ok(ids
        .iter()
        .filter_map(|id| found.iter().find(|item| &item.id == id).cloned())
        .collect())
}
