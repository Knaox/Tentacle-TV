//! LES EXTENSIONS — axe 5 : le contrat GÉNÉRIQUE qu'une extension du serveur
//! déclare. Aucune ligne propre à une extension.
//!
//! Une extension est un plugin du serveur Tentacle (`/api/plugins/active`) :
//! elle peut dire où en est un titre HORS bibliothèque et offrir de le
//! demander (`titles`), proposer des résultats de recherche (`search`), et
//! régler la place de ses pages (`navigation`). Le cœur ne sait rien de ce
//! qu'elle fait : il lit ce qu'elle DÉCLARE, valide chaque champ de ce qu'elle
//! répond, et bâtit les adresses de ses routes.
//!
//! Chaque règle est le portage à l'identique d'une règle TypeScript
//! (`packages/shared/src/search/plugin*.ts`, `plugins/pluginNavigation.ts`),
//! prouvé par la parité (`core/parity/extensions/`), et répond par la porte.
//! Sans serveur Tentacle (mode direct), il n'y a pas d'extension : aucune
//! source, donc rien à l'écran (`remote`).

pub mod door_search;
pub mod door_titles;
pub mod handheld;
pub mod names;
pub mod navigation;
pub mod notification_target;
#[cfg(test)]
mod notification_target_tests;
pub mod pages;
pub mod remote;
pub mod screen_door;
#[cfg(test)]
mod screen_door_tests;
pub mod search;
pub mod search_read;
pub mod season_pick;
#[cfg(test)]
mod season_pick_tests;
#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;
pub mod text;
pub mod title_gate;
pub mod title_request;
pub mod title_seasons;
pub mod title_state;
pub mod titles;
pub mod titles_mine;
pub mod views;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::capabilities::{Feature, Supply};
use crate::context::CoreContext;
use crate::door::Refusal;
use door_search::{ExtSearchAnswer, ExtSearchIntent};
use door_titles::{TitlesAnswer, TitlesIntent};
use handheld::{HandheldAnswer, HandheldIntent};
use pages::{ViewsAnswer, ViewsIntent};
use remote::{RemoteAnswer, RemoteIntent};
use screen_door::{ExtScreenAnswer, ExtScreenIntent};
use views::ViewDocument;

/// Les fonctions de ce domaine : une extension est un plugin du serveur
/// Tentacle — sans lui (mode direct), aucune source, donc rien à l'écran.
pub const FEATURES: &[Feature] = &[
    Feature::new("extensions.titles", &[Supply::Tentacle]),
    Feature::new("extensions.search", &[Supply::Tentacle]),
    Feature::new("extensions.navigation", &[Supply::TentacleWith("plugins.navigation")]),
    // Les pages d'une extension dessinées par l'app (contrat déclaratif, `views/`).
    Feature::new("extensions.views", &[Supply::TentacleWith("plugins.views")]),
];

/// Ce qu'un client demande à ce domaine.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum ExtensionsIntent {
    Titles(TitlesIntent),
    Search(ExtSearchIntent),
    Views(ViewsIntent),
    Remote(RemoteIntent),
    Screen(ExtScreenIntent),
    Handheld(HandheldIntent),
}

/// Ce que ce domaine répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum ExtensionsAnswer {
    Titles(TitlesAnswer),
    Search(ExtSearchAnswer),
    Views(ViewsAnswer),
    Remote(RemoteAnswer),
    Screen(ExtScreenAnswer),
    Handheld(HandheldAnswer),
}

/// Ce que ce domaine dit de lui-même, sans qu'on le lui demande.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ExtensionsEvent {
    /// Une vue surveillée a changé (relecture, génération de l'extension) : la voici.
    ViewUpdated { handle: u32, view: Box<ViewDocument> },
    /// Une vue surveillée ne se relit plus (code d'une liste fermée) ; la dernière reste affichée.
    ViewLost { handle: u32, code: String },
}

pub async fn handle(context: &CoreContext, intent: ExtensionsIntent) -> Result<ExtensionsAnswer, Refusal> {
    Ok(match intent {
        ExtensionsIntent::Titles(intent) => ExtensionsAnswer::Titles(door_titles::handle(intent)),
        ExtensionsIntent::Search(intent) => ExtensionsAnswer::Search(door_search::handle(intent)),
        ExtensionsIntent::Views(intent) => ExtensionsAnswer::Views(pages::handle(context, intent).await?),
        ExtensionsIntent::Remote(intent) => ExtensionsAnswer::Remote(remote::handle(context, intent).await?),
        ExtensionsIntent::Screen(intent) => ExtensionsAnswer::Screen(screen_door::handle(intent)),
        ExtensionsIntent::Handheld(intent) => ExtensionsAnswer::Handheld(handheld::handle(context, intent).await?),
    })
}
