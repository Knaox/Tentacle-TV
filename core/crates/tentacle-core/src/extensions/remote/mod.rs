//! LA PARTIE ACTIVE des contrats `titles` et `search` : ce qu'une app sans
//! couche HTTP à elle (le bureau) demande au moteur. Les portes d'à côté
//! (`door_titles`, `door_search`) rendent des règles PURES à un client qui
//! envoie lui-même ; ici le moteur lit les extensions du compte, bâtit les
//! adresses avec ces mêmes règles, envoie, valide — et ne sait toujours rien
//! de ce qu'une extension fait. Aucun nom d'extension.

pub mod active;
pub mod search;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_seasons;
pub mod titles;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::title_seasons::{TitleSeason, TitleSeasonsAnswer};
use crate::extensions::title_state::{TitleRequestOutcome, TitleState};
use crate::extensions::titles_mine::MyTitle;
use search::{ExternalFilmographyAsk, ExternalSearchAsk, ExternalSearchPass};
use titles::TitlesGate;

/// Ce qu'une app demande des titres et de la recherche hors bibliothèque.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "ExtRemoteIntent")]
pub enum RemoteIntent {
    /// Ce que le compte peut faire des titres hors bibliothèque (relit la liste des extensions si elle a vieilli).
    TitlesGate {},
    /// Où en sont ces titres (« movie:603 », « tv:1399 ») — la pastille au repos, l'offre au survol.
    TitleStates { keys: Vec<String>, lang: String },
    /// Le geste « demander » ; `seasons` : les saisons choisies d'une série.
    TitleRequest {
        key: String,
        lang: String,
        #[serde(default)]
        #[ts(optional)]
        seasons: Option<Vec<i64>>,
    },
    /// Les saisons d'une série, à choisir sur place.
    TitleSeasons { key: String, lang: String },
    /// La feuille des saisons d'une série : ce que l'extension dit ET ce que la bibliothèque a
    /// (`seriesId` : la série dans la bibliothèque, quand elle y est).
    TitleSeasonSheet {
        key: String,
        lang: String,
        #[serde(default)]
        #[ts(optional)]
        series_id: Option<String>,
    },
    /// Les saisons manquantes, demandables, de séries de la bibliothèque.
    TitleGaps { keys: Vec<String>, lang: String },
    /// Les titres que le compte attend.
    MyTitles { lang: String },
    /// Une passe de la recherche hors bibliothèque.
    ExternalSearch(ExternalSearchAsk),
    /// La filmographie hors bibliothèque d'une personne.
    ExternalFilmography(ExternalFilmographyAsk),
    /// Où mène une notification au clic : sa cible (un titre, une page d'extension), sinon son type
    /// (`notificationDestination.ts`).
    NotificationDestination {
        kind: String,
        #[serde(default)]
        #[ts(optional)]
        ref_id: Option<String>,
        #[serde(default)]
        #[ts(type = "unknown")]
        target: Value,
        lang: String,
    },
    /// Oublie la liste des extensions gardée (une extension vient d'être installée, allumée, éteinte).
    ExtensionsChanged {},
}

/// Ce que cette partie répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export, rename = "ExtRemoteAnswer")]
pub enum RemoteAnswer {
    TitlesGate(TitlesGate),
    TitleStates(BTreeMap<String, TitleState>),
    /// `null` : la demande n'a pas pu partir (route absente, réseau, réponse illisible).
    TitleRequest(Option<TitleRequestOutcome>),
    /// `null` : l'extension ne sait pas dire les saisons.
    TitleSeasons(Option<TitleSeasonsAnswer>),
    TitleSeasonSheet(Box<titles::SeasonSheet>),
    TitleGaps(BTreeMap<String, Vec<TitleSeason>>),
    MyTitles(Vec<MyTitle>),
    ExternalSearch(Box<ExternalSearchPass>),
    ExternalFilmography(Box<ExternalSearchPass>),
    /// `null` : la notification ne mène nulle part ici.
    NotificationDestination(Option<String>),
    ExtensionsChanged(bool),
}

pub async fn handle(context: &CoreContext, intent: RemoteIntent) -> Result<RemoteAnswer, Refusal> {
    Ok(match intent {
        RemoteIntent::TitlesGate {} => RemoteAnswer::TitlesGate(titles::titles_gate(context).await),
        RemoteIntent::TitleStates { keys, lang } => {
            RemoteAnswer::TitleStates(titles::title_states(context, &keys, &lang).await)
        }
        RemoteIntent::TitleRequest { key, lang, seasons } => {
            RemoteAnswer::TitleRequest(titles::request_title(context, &key, &lang, seasons).await)
        }
        RemoteIntent::TitleSeasons { key, lang } => {
            RemoteAnswer::TitleSeasons(titles::title_seasons(context, &key, &lang).await)
        }
        RemoteIntent::TitleSeasonSheet { key, lang, series_id } => RemoteAnswer::TitleSeasonSheet(Box::new(
            titles::season_sheet(context, &key, &lang, series_id.as_deref()).await,
        )),
        RemoteIntent::TitleGaps { keys, lang } => {
            RemoteAnswer::TitleGaps(titles::title_gaps(context, &keys, &lang).await)
        }
        RemoteIntent::MyTitles { lang } => RemoteAnswer::MyTitles(titles::my_titles(context, &lang).await),
        RemoteIntent::ExternalSearch(ask) => {
            RemoteAnswer::ExternalSearch(Box::new(search::external_search(context, &ask).await))
        }
        RemoteIntent::ExternalFilmography(ask) => {
            RemoteAnswer::ExternalFilmography(Box::new(search::external_filmography(context, &ask).await))
        }
        RemoteIntent::NotificationDestination {
            kind,
            ref_id,
            target,
            lang,
        } => RemoteAnswer::NotificationDestination(
            crate::extensions::notification_target::notification_destination(
                context,
                &kind,
                ref_id.as_deref(),
                &target,
                &lang,
            )
            .await,
        ),
        RemoteIntent::ExtensionsChanged {} => {
            active::forget(context);
            RemoteAnswer::ExtensionsChanged(true)
        }
    })
}
