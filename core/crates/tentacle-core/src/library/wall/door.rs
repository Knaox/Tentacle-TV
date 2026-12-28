//! Ce que la porte rend du mur (`library.*`).
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::evening::{self, EveningTitle};
use super::kept;
use super::languages::{self, WallLanguages};
use super::list::{WallList, list};
use super::listed;
use super::order::{self, WallOrder};
use super::page::{self, WallFacts, WallPage};
use super::pick::{WallPick, draw};
use super::series_now::{SeriesNow, series_now};
use super::sort::{self, WallSort};
use super::tile::TitleTile;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::absent::merge::ListPresence;
use crate::library::account::watchlist::parse_watch_stage_filter;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::catalog::browse::BrowseState;
use crate::library::collection::favorites::FavoritesGroupMode;
use crate::library::remote::account::UserList;
use crate::library::remote::user_list_view::UserListShape;

/// Où l'on arrive : l'état de la barre, et les tris offerts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WallArrival {
    pub state: BrowseState,
    pub sorts: Vec<WallSort>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum WallIntent {
    /// L'état d'arrivée d'une bibliothèque (le dernier tri choisi ici, la couleur d'office), ou d'une liste (sans
    /// `libraryId`).
    WallArrival {
        #[serde(default)]
        #[ts(optional = nullable)]
        library_id: Option<String>,
    },
    /// Garde le tri choisi pour cette bibliothèque, sur l'appareil.
    WallKeepSort {
        library_id: String,
        state: Box<BrowseState>,
    },
    /// Une page de la bibliothèque, en tuiles ; `whole` : tout le reste d'un coup (la couleur, les repères la veulent entière).
    Wall {
        library_id: String,
        state: Box<BrowseState>,
        #[serde(default)]
        #[ts(optional = nullable, type = "number | null")]
        page_start: Option<i64>,
        #[serde(default)]
        #[ts(optional)]
        whole: Option<bool>,
        image_sizes: CardImageSizes,
    },
    /// L'ordre d'un mur déjà montré, d'après les tons appris depuis ; `null` : il n'est plus retenu.
    WallOrder {
        library_id: String,
        state: Box<BrowseState>,
    },
    /// Le mur entier tel que cet appareil l'a montré la dernière fois, dans son ordre, sans réseau : il se montre tout de
    /// suite et `wall` le relit derrière ; `null` : rien de gardé, ou un mur filtré, ou un autre tri que la couleur.
    WallKept {
        library_id: String,
        state: Box<BrowseState>,
        image_sizes: CardImageSizes,
    },
    /// L'ordre d'une grille rangée par couleur, pour l'ouverture suivante (un client qui montre des cartes, pas des tuiles).
    WallKeepOrder {
        library_id: String,
        state: Box<BrowseState>,
        ids: Vec<String>,
    },
    /// Cet ordre ; vide : rien de gardé.
    WallKeptOrder {
        library_id: String,
        state: Box<BrowseState>,
    },
    /// Les tuiles de ces titres, relues : un geste vient d'en changer un, le reste du mur ne se relit pas.
    WallTiles {
        ids: Vec<String>,
        image_sizes: CardImageSizes,
    },
    /// Les nombres de l'en-tête ; `null` : ils n'ont pas pu être lus.
    WallFacts {
        library_id: String,
    },
    /// Les langues où filtrer cette bibliothèque, chacune son nom écrit ; `null` : ce Jellyfin ne sait pas filtrer.
    WallLanguages {
        library_id: String,
        locale: String,
    },
    /// « Au hasard » : un titre pas encore vu ; `deck` : ce que la demande d'avant a laissé, `shown` : celui qu'on montre.
    WallPick {
        library_id: String,
        state: Box<BrowseState>,
        #[serde(default)]
        #[ts(optional, as = "Option<Vec<String>>")]
        deck: Vec<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        shown: Option<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    /// La série en cours d'une bibliothèque de séries ; `null` : elle n'en a pas.
    WallSeriesNow {
        library_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    /// Ma liste ou Mes favoris, en tuiles : les mêmes demandes que `userListPage`.
    WallList {
        list: UserList,
        state: Box<BrowseState>,
        kind: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        stage: Option<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        group: Option<FavoritesGroupMode>,
        #[serde(default)]
        #[ts(optional = nullable)]
        presence: Option<ListPresence>,
        image_sizes: CardImageSizes,
    },
    /// Met ces titres dans la liste, ou les en retire ; rend les clés des tuiles refusées (vide : tout est fait).
    WallSetListed {
        list: UserList,
        tiles: Vec<TitleTile>,
        on: bool,
    },
    /// « Lancer la soirée » : ces titres se liront à la suite. Rend ceux qu'elle retient ; vide : rien à lire.
    EveningStart {
        ids: Vec<String>,
        /// On ne montre que des titres vus : ils en sont.
        #[serde(default)]
        #[ts(optional, as = "Option<bool>")]
        watched_only: bool,
        #[serde(default)]
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    EveningStop,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum WallAnswer {
    WallArrival(WallArrival),
    WallKeepSort(()),
    Wall(Box<WallPage>),
    WallOrder(Option<WallOrder>),
    WallKept(Option<Box<WallPage>>),
    WallKeepOrder(()),
    WallKeptOrder(Vec<String>),
    WallTiles(Vec<TitleTile>),
    WallFacts(Option<WallFacts>),
    WallLanguages(Option<WallLanguages>),
    WallPick(WallPick),
    WallSeriesNow(Option<SeriesNow>),
    WallList(Box<WallList>),
    WallSetListed(Vec<String>),
    EveningStart(Vec<EveningTitle>),
    EveningStop(()),
}

pub async fn handle(context: &CoreContext, intent: WallIntent) -> Result<WallAnswer, Refusal> {
    use WallAnswer as A;
    use WallIntent as I;
    Ok(match intent {
        I::WallArrival { library_id } => A::WallArrival(match library_id {
            Some(id) => WallArrival {
                state: sort::arrival(context, &id).await,
                sorts: sort::library_sorts(),
            },
            None => WallArrival {
                state: sort::list_arrival(),
                sorts: sort::list_sorts(false),
            },
        }),
        I::WallKeepSort { library_id, state } => {
            sort::keep(context, &library_id, &state).await;
            A::WallKeepSort(())
        }
        I::Wall {
            library_id,
            state,
            page_start,
            whole,
            image_sizes,
        } => {
            let whole = whole == Some(true);
            let page = page::wall(context, &library_id, &state, page_start, whole, image_sizes).await?;
            A::Wall(Box::new(page))
        }
        I::WallOrder { library_id, state } => A::WallOrder(order::order(context, &library_id, &state)),
        I::WallKept {
            library_id,
            state,
            image_sizes,
        } => A::WallKept(kept::page(context, &library_id, &state, image_sizes).map(Box::new)),
        I::WallKeepOrder { library_id, state, ids } => {
            kept::keep_order(context, &library_id, &state, &ids);
            A::WallKeepOrder(())
        }
        I::WallKeptOrder { library_id, state } => A::WallKeptOrder(kept::order_of(context, &library_id, &state)),
        I::WallTiles { ids, image_sizes } => A::WallTiles(page::some_tiles(context, &ids, image_sizes).await?),
        I::WallFacts { library_id } => A::WallFacts(page::facts(context, &library_id).await?),
        I::WallLanguages { library_id, locale } => {
            A::WallLanguages(languages::languages(context, &library_id, &locale).await?)
        }
        I::WallPick {
            library_id,
            state,
            deck,
            shown,
            image_sizes,
        } => A::WallPick(draw(context, &library_id, &state, deck, shown.as_deref(), image_sizes).await?),
        I::WallSeriesNow {
            library_id,
            image_sizes,
        } => A::WallSeriesNow(series_now(context, &library_id, image_sizes).await?),
        I::WallList {
            list: which,
            state,
            kind,
            stage,
            group,
            presence,
            image_sizes,
        } => {
            let shape = UserListShape {
                kind: &kind,
                stage: parse_watch_stage_filter(stage.as_deref()),
                group: group.unwrap_or_default(),
                presence: presence.unwrap_or_default(),
            };
            A::WallList(Box::new(list(context, which, &state, shape, image_sizes).await?))
        }
        I::WallSetListed { list, tiles, on } => A::WallSetListed(listed::set(context, list, &tiles, on).await),
        I::EveningStart {
            ids,
            watched_only,
            image_sizes,
        } => A::EveningStart(evening::start(context, &ids, watched_only, image_sizes).await?),
        I::EveningStop => {
            evening::stop(context);
            A::EveningStop(())
        }
    })
}
