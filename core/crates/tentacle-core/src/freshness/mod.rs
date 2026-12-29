//! LA FRAÎCHEUR des réponses — combien de temps une réponse vaut, ce qui la périme, ce qui s'en garde
//! pour l'ouverture. Décidé ici une fois ; chaque client l'APPLIQUE à son cache (React Query au mobile,
//! `tentacle-gpui-kit/src/engine` au bureau) et ne connaît plus ni durée, ni liste de clés à invalider.
//!
//! - `reads` : les LECTURES de la porte — leur durée, de quoi elles parlent (`Subject`) ;
//! - `writes` : les GESTES — ce qu'ils changent, et la lecture que leur réponse remplace déjà ;
//! - `views` : les demandes que le bureau COMPOSE de plusieurs intentions, sous leur nom à lui ;
//! - `stale` : l'évènement qui dit ce qui vient de se périmer (`freshness/stale`, `freshness/everything`) ;
//! - `music` : la musique qui change ailleurs (`music:*`), en rafale ou après une coupure du canal ;
//! - `launch` : la dernière réponse des lectures du premier écran, gardée pour l'ouverture suivante ;
//! - `pages` : celle des pages d'Octave, montrée à leur ouverture et servie hors ligne.
//!
//! Ajouter une lecture ou un geste : une ligne dans `reads` ou `writes`. Sans ligne, une réponse vaut
//! `DEFAULT_FRESH_S` et aucun évènement ne la périme.

pub mod key;
pub mod launch;
pub mod music;
pub mod pages;
mod pages_adopt;
mod pages_lists;
pub mod pages_shelf;
pub mod reads;
mod reads_octave;
pub mod stale;
pub mod views;
pub mod writes;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use key::Split;
use launch::LaunchKept;
use reads::Read;
use views::View;

/// Une lecture sans ligne au tableau : la durée ordinaire d'un écran.
pub const DEFAULT_FRESH_S: u32 = 30;
/// Combien de temps une réponse que plus rien ne montre reste en mémoire.
pub const KEEP_S: u32 = 30 * 60;
/// Une donnée que l'écran RÈGLE se redemande à chaque visite ; lue ou posée il y a moins que ça, non : la
/// page se remonte, ou son geste n'a pas fini de s'écrire.
pub const SETTLED_S: u32 = 3;
/// Au lancement, un contenu gardé est montré : sa relecture attend au plus ce temps que le serveur ait dit
/// ce qu'il sait faire (sinon elle serait refaite).
pub const LAUNCH_PATIENCE_MS: u32 = 2_000;

/// De quoi parle une réponse : ce qu'un évènement ou un geste vient de changer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "FreshnessSubject")]
pub enum Subject {
    /// La mise en page de l'accueil, sa bannière.
    Home,
    Resume,
    NextUp,
    Watched,
    Latest,
    Featured,
    /// Les bibliothèques, leurs comptes et leurs genres.
    Libraries,
    Watchlist,
    Favorites,
    Ratings,
    Recommendations,
    LikedPeople,
    SearchHistory,
    Navigation,
    Notifications,
    Tickets,
    Sharing,
    /// Les documents de préférences du compte.
    Preferences,
    /// Les droits du compte.
    Rights,
    /// Les appareils et les sessions du compte.
    Devices,
    LinkedAccounts,
    Avatars,
    Family,
    Extensions,
    /// Les titres demandés à une extension.
    Requests,
    /// Un geste vient d'aboutir chez une extension : ses compteurs ont pu bouger.
    ExtensionActs,
    MusicLibrary,
    MusicPlaylists,
    MusicLikes,
    MusicShelves,
    MusicSearches,
    /// Le tri et l'ordre gardés d'une liste de titres.
    MusicOrders,
    /// Les titres hors bibliothèque que le compte attend.
    MusicPending,
    /// L'état d'« Enrichir » d'une playlist.
    MusicEnrich,
    /// Les sorties que le compte importe (lien, fichiers).
    MusicReleases,
    /// Ce qui est gardé sur l'appareil.
    Kept,
    Administration,
    /// Ce que le serveur déclare savoir faire.
    Server,
}

/// Quand l'état d'un TITRE change (vu, reprise, favori, Ma liste) : la réponse en dépend-elle ?
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "FreshnessTitles")]
pub enum Titles {
    /// Non.
    No,
    /// Seulement si elle MONTRE l'un de ces titres (une liste de cartes).
    IfShown,
    /// Oui, quel que soit le titre (une fiche dépend aussi de ses épisodes).
    Any,
}

/// Une lecture du tableau, telle qu'un client la reçoit.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FreshnessRead {
    /// `domaine.type`, `domaine.type:valeur` (voir `splits`), ou un domaine entier.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    /// `null` : la réponse ne dépend que de la question, elle ne vieillit pas.
    pub fresh_ms: Option<u64>,
    pub about: Vec<Subject>,
    pub titles: Titles,
    /// Gardée pour l'ouverture suivante.
    pub launch: bool,
    /// Le champ de la question qui NOMME ce dont elle parle (la playlist) : une annonce qui en nomme une autre ne la périme pas.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub named: Option<crate::wire::FixedStr>,
}

/// Un geste dont la réponse EST la réponse d'une lecture, déjà relue.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FreshnessReread {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    /// Le `type` de la lecture, dans le même domaine.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub read: crate::wire::FixedStr,
    /// Les champs du geste que la lecture porte aussi.
    pub fields: Vec<String>,
}

/// Le tableau entier : lu une fois au démarrage, il ne change pas.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FreshnessTable {
    pub default_fresh_ms: u64,
    pub keep_ms: u64,
    pub settled_ms: u64,
    pub launch_patience_ms: u32,
    /// Les intentions dont UN champ change le sujet.
    pub splits: Vec<FreshnessSplit>,
    pub reads: Vec<FreshnessRead>,
    pub rereads: Vec<FreshnessReread>,
}

/// `library.homeRowCards` se lit d'après son champ `row` : `library.homeRowCards:resume`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FreshnessSplit {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    /// Le chemin du champ (`row`, `row.kind`).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub field: crate::wire::FixedStr,
}

/// Une demande composée par le bureau, sous le nom qu'il lui donne (`QueryKey`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FreshnessView {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub name: crate::wire::FixedStr,
    pub fresh_ms: u64,
    pub about: Vec<Subject>,
    /// L'état d'un titre la change.
    pub titles: bool,
}

/// Tout ce que le bureau applique.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FreshnessViews {
    pub settled_ms: u64,
    pub views: Vec<FreshnessView>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum FreshnessIntent {
    /// Le tableau des lectures de la porte.
    Table,
    /// Celui des demandes que le bureau compose.
    Views,
    /// Ce que le compte a vu au dernier lancement, pour le montrer tout de suite.
    Launch,
    /// Les pages d'Octave gardées sur l'appareil, pour les montrer tout de suite. `build` : celui de l'app (sa version et son
    /// numéro) ; une vue composée par un autre build n'est jamais rendue.
    Pages { build: String },
    /// Des lignes de l'ancienne base de l'app mobile (jusqu'à la 1.50), reprises une fois.
    AdoptPages { rows: Vec<String> },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum FreshnessAnswer {
    Table(FreshnessTable),
    Views(FreshnessViews),
    Launch(Vec<LaunchKept>),
    Pages(Vec<LaunchKept>),
    AdoptPages,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum FreshnessEvent {
    /// Ces réponses ne valent plus : ce qui est montré se relit, le reste à sa prochaine visite.
    Stale {
        about: Vec<Subject>,
        /// L'état de titres a changé : lesquels ; `[]` : on ne sait pas lesquels ; `null` : aucun.
        titles: Option<Vec<String>>,
        /// De quoi exactement : des playlists (leur identifiant), des listes (leur clé). `null` : tout ce dont parle `about`.
        #[serde(default)]
        names: Option<Vec<String>>,
        /// Un geste de CET appareil l'a changé : qui l'a fait le montre déjà.
        #[serde(default)]
        here: bool,
    },
    /// Les droits du compte ont changé : ce qui se montre se relit, tout le reste s'oublie.
    Rights,
    /// Tout est à relire. `forget` : un autre compte, un autre serveur — rien de ce qui est gardé ne se montre.
    Everything { forget: bool },
}

const fn ms(seconds: u32) -> u64 {
    seconds as u64 * 1_000
}

fn table() -> FreshnessTable {
    let read = |read: &Read| FreshnessRead {
        key: read.key,
        fresh_ms: read.fresh_s.map(ms),
        about: read.about.to_vec(),
        titles: read.titles,
        launch: read.launch,
        named: read.named,
    };
    let split = |split: &Split| FreshnessSplit {
        key: split.key,
        field: split.field,
    };
    FreshnessTable {
        default_fresh_ms: ms(DEFAULT_FRESH_S),
        keep_ms: ms(KEEP_S),
        settled_ms: ms(SETTLED_S),
        launch_patience_ms: LAUNCH_PATIENCE_MS,
        splits: key::SPLITS.iter().map(split).collect(),
        reads: reads::READS.iter().map(read).collect(),
        rereads: writes::rereads(),
    }
}

fn views() -> FreshnessViews {
    let view = |view: &View| FreshnessView {
        name: view.name,
        fresh_ms: ms(view.fresh_s),
        about: view.about.to_vec(),
        titles: view.titles,
    };
    FreshnessViews {
        settled_ms: ms(SETTLED_S),
        views: views::VIEWS.iter().map(view).collect(),
    }
}

pub fn handle(context: &CoreContext, intent: FreshnessIntent) -> Result<FreshnessAnswer, Refusal> {
    Ok(match intent {
        FreshnessIntent::Table => FreshnessAnswer::Table(table()),
        FreshnessIntent::Views => FreshnessAnswer::Views(views()),
        FreshnessIntent::Launch => FreshnessAnswer::Launch(launch::kept(context)?),
        FreshnessIntent::Pages { build } => {
            pages::opened_by(context, build);
            FreshnessAnswer::Pages(pages::kept(context)?)
        }
        FreshnessIntent::AdoptPages { rows } => {
            pages_adopt::adopt(context, &rows);
            FreshnessAnswer::AdoptPages
        }
    })
}

#[cfg(test)]
mod music_tests;
#[cfg(test)]
mod tests;
