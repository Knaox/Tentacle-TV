//! LA BIBLIOTHÈQUE — axe 2 : ce qui décide des DONNÉES affichées. Cartes,
//! accueil et rangées, bibliothèques et leurs groupes, fiche, recherche,
//! données du compte, ajouts en direct, pannes et connectivité.
//!
//! Chaque règle est le portage à l'identique d'une règle TypeScript, prouvé
//! par la parité (`core/parity/library/`), et répond par la porte
//! (`library.*`). Ce qui décide du FOCUS et de la télécommande n'est pas ici.
//!
//! Les intentions sont rangées par SUJET (`cards::door`, `groups::door`,
//! `health::door`, `home::door`…) : chaque sujet a les siennes, ce fichier ne fait que les
//! réunir. Leur `type` est unique dans tout le domaine.

pub mod absent;
pub mod account;
pub mod cards;
pub mod catalog;
pub mod collection;
pub mod deletion;
pub mod destination;
pub mod detail;
pub mod features;
pub mod groups;
pub mod health;
pub mod home;
pub mod js_num;
pub mod js_uri;
pub mod live;
pub mod nav_bar;
pub mod reel;
pub mod remote;
pub mod screen_door;
#[cfg(test)]
mod screen_door_tests;
pub mod search;
#[cfg(test)]
pub(crate) mod testing;
pub mod wall;
pub mod whats_new;

pub use features::FEATURES;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use absent::door::{AbsentAnswer, AbsentIntent};
use account::door::{AccountAnswer, AccountIntent};
use cards::door::{CardsAnswer, CardsIntent};
use catalog::browse_door::{BrowseAnswer, BrowseIntent};
use catalog::door::{CatalogAnswer, CatalogIntent};
use collection::door::{CollectionAnswer, CollectionIntent};
use deletion::door::{DeletionAnswer, DeletionIntent};
use detail::door::{DetailAnswer, DetailIntent};
use detail::fiche_door::{FicheAnswer, FicheIntent};
use detail::personal_door::{PersonalAnswer, PersonalIntent};
use groups::door::{GroupsAnswer, GroupsIntent};
use health::door::{HealthAnswer, HealthIntent};
use home::door::{HomeAnswer, HomeIntent};
use home::hero_door::{HeroAnswer, HeroIntent};
use live::channel_door::{ChannelAnswer, ChannelIntent};
use live::door::{LiveAnswer, LiveIntent};
use live::session_door::{LiveSessionAnswer, LiveSessionIntent};
use nav_bar::{NavBarAnswer, NavBarIntent};
use remote::cards_door::{CardsAnswerRemote, CardsIntentRemote};
use remote::data_door::{RemoteDataAnswer, RemoteDataIntent};
use remote::door::{RemoteHomeAnswer, RemoteHomeIntent};
use screen_door::{LibraryScreenAnswer, LibraryScreenIntent};
use search::door::{SearchAnswer, SearchIntent};
use search::query_door::{SearchQueryAnswer, SearchQueryIntent};
use wall::door::{WallAnswer, WallIntent};
use whats_new::door::{WhatsNewAnswer, WhatsNewIntent};

/// Ce qu'un client demande à ce domaine.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum LibraryIntent {
    Absent(AbsentIntent),
    Account(AccountIntent),
    Cards(CardsIntent),
    Catalog(CatalogIntent),
    Collection(CollectionIntent),
    Detail(DetailIntent),
    Groups(GroupsIntent),
    Health(HealthIntent),
    Hero(HeroIntent),
    Home(HomeIntent),
    Live(LiveIntent),
    LiveSession(LiveSessionIntent),
    Channel(ChannelIntent),
    RemoteCards(CardsIntentRemote),
    RemoteData(RemoteDataIntent),
    RemoteHome(RemoteHomeIntent),
    Search(SearchIntent),
    Personal(PersonalIntent),
    SearchQuery(SearchQueryIntent),
    Fiche(FicheIntent),
    Deletion(DeletionIntent),
    Browse(BrowseIntent),
    WhatsNew(WhatsNewIntent),
    NavBar(NavBarIntent),
    Screen(LibraryScreenIntent),
    Wall(WallIntent),
}

/// Ce que ce domaine répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum LibraryAnswer {
    Absent(AbsentAnswer),
    Account(AccountAnswer),
    Cards(CardsAnswer),
    Catalog(CatalogAnswer),
    Collection(CollectionAnswer),
    Detail(DetailAnswer),
    Groups(GroupsAnswer),
    Health(HealthAnswer),
    Hero(HeroAnswer),
    Home(HomeAnswer),
    Live(LiveAnswer),
    LiveSession(LiveSessionAnswer),
    Channel(ChannelAnswer),
    RemoteCards(CardsAnswerRemote),
    RemoteData(RemoteDataAnswer),
    RemoteHome(RemoteHomeAnswer),
    Search(SearchAnswer),
    Personal(PersonalAnswer),
    SearchQuery(SearchQueryAnswer),
    Fiche(FicheAnswer),
    Deletion(DeletionAnswer),
    Browse(BrowseAnswer),
    WhatsNew(WhatsNewAnswer),
    NavBar(NavBarAnswer),
    Screen(LibraryScreenAnswer),
    Wall(WallAnswer),
}

/// Ce que ce domaine dit de lui-même, sans qu'on le lui demande — en direct,
/// ce que le serveur Tentacle dit d'ordinaire aux clients par son canal.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum LibraryEvent {
    /// Des rangées sont à rafraîchir (le `home:update` du serveur) : leurs
    /// noms (`CarouselId`) et les clés de cache qu'elles invalident.
    #[serde(rename = "homeUpdate", rename_all = "camelCase")]
    HomeUpdate {
        /// Le compte concerné ; `null` : tous (la bibliothèque a changé).
        user_id: Option<String>,
        carousels: Vec<String>,
        query_keys: Vec<Vec<String>>,
    },
    /// Un geste du compte sur un titre (favori, vu, Ma liste) : `pending`
    /// tant que Jellyfin n'a pas répondu (ce que le geste change), puis ce
    /// que Jellyfin dit du titre — ou `failed` : le geste est défait.
    #[serde(rename = "userData", rename_all = "camelCase")]
    UserData {
        item_id: String,
        user_data: Option<crate::jellyfin::models::UserItemData>,
        pending: bool,
        failed: bool,
    },
    /// La santé de Jellyfin a changé (le `server:jellyfin` du serveur).
    #[serde(rename = "jellyfinHealth")]
    JellyfinHealth { health: health::outage::JellyfinHealth },
    /// Un message du canal du serveur, tel quel, pour ce qui vit encore hors du moteur (`channelRelay`).
    #[serde(rename = "channelMessage")]
    ChannelMessage {
        #[ts(type = "Record<string, unknown>")]
        message: serde_json::Value,
    },
    /// Où en est ce canal (`channelRelay`).
    #[serde(rename = "channelStatus")]
    ChannelStatus {
        status: live::server_channel::ChannelStatus,
    },
    /// Une suppression avance : un lot de plus est passé (`removed` : ce
    /// qu'il a supprimé, à retirer des listes affichées tout de suite).
    #[serde(rename = "deletionProgress", rename_all = "camelCase")]
    DeletionProgress {
        total: usize,
        processed: usize,
        stopping: bool,
        removed: Vec<String>,
    },
}

pub async fn handle(context: &CoreContext, intent: LibraryIntent) -> Result<LibraryAnswer, Refusal> {
    Ok(match intent {
        LibraryIntent::Absent(intent) => LibraryAnswer::Absent(absent::door::handle(context, intent).await?),
        LibraryIntent::Account(intent) => LibraryAnswer::Account(account::door::handle(intent)),
        LibraryIntent::Cards(intent) => LibraryAnswer::Cards(cards::door::handle(intent)),
        LibraryIntent::Catalog(intent) => LibraryAnswer::Catalog(catalog::door::handle(intent)),
        LibraryIntent::Collection(intent) => {
            LibraryAnswer::Collection(collection::door::handle(context, intent).await?)
        }
        LibraryIntent::Detail(intent) => LibraryAnswer::Detail(detail::door::handle(intent)),
        LibraryIntent::Groups(intent) => LibraryAnswer::Groups(groups::door::handle(intent)),
        LibraryIntent::Health(intent) => LibraryAnswer::Health(health::door::handle(intent)),
        LibraryIntent::Hero(intent) => LibraryAnswer::Hero(home::hero_door::handle(intent)),
        LibraryIntent::Home(intent) => LibraryAnswer::Home(home::door::handle(intent)),
        LibraryIntent::Live(intent) => LibraryAnswer::Live(live::door::handle(intent)),
        LibraryIntent::LiveSession(intent) => LibraryAnswer::LiveSession(live::session_door::handle(context, intent)?),
        LibraryIntent::Channel(intent) => LibraryAnswer::Channel(live::channel_door::handle(context, intent)),
        LibraryIntent::RemoteCards(intent) => {
            LibraryAnswer::RemoteCards(remote::cards_door::handle(context, intent).await?)
        }
        LibraryIntent::RemoteData(intent) => {
            LibraryAnswer::RemoteData(remote::data_door::handle(context, intent).await?)
        }
        LibraryIntent::RemoteHome(intent) => LibraryAnswer::RemoteHome(remote::door::handle(context, intent).await?),
        LibraryIntent::Search(intent) => LibraryAnswer::Search(search::door::handle(intent)),
        LibraryIntent::SearchQuery(intent) => {
            LibraryAnswer::SearchQuery(search::query_door::handle(context, intent).await?)
        }
        LibraryIntent::Fiche(intent) => LibraryAnswer::Fiche(detail::fiche_door::handle(context, intent).await?),
        LibraryIntent::Personal(intent) => {
            LibraryAnswer::Personal(detail::personal_door::handle(context, intent).await?)
        }
        LibraryIntent::Deletion(intent) => LibraryAnswer::Deletion(deletion::door::handle(context, intent).await?),
        LibraryIntent::Browse(intent) => LibraryAnswer::Browse(catalog::browse_door::handle(context, intent)),
        LibraryIntent::WhatsNew(intent) => LibraryAnswer::WhatsNew(whats_new::door::handle(context, intent).await?),
        LibraryIntent::NavBar(intent) => LibraryAnswer::NavBar(nav_bar::handle(context, intent).await?),
        LibraryIntent::Screen(intent) => LibraryAnswer::Screen(screen_door::handle(intent)),
        LibraryIntent::Wall(intent) => LibraryAnswer::Wall(wall::door::handle(context, intent).await?),
    })
}
