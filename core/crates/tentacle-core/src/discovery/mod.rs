//! LA DÉCOUVERTE — axe 5 : recommandations, tendances, bandes-annonces, arrivées.
//!
//! « Pour vous » se sert par qui le peut : la page du serveur Tentacle,
//! relayée telle quelle, ou — sans serveur — celle que le cœur calcule à
//! partir de Jellyfin avec le jeton du compte (`reco_direct`), sans clé TMDB.
//! Les deux ont la MÊME forme (`reco_page`) : le client ne voit pas la
//! différence. Les arrivées dans la bibliothèque s'annoncent par le serveur
//! quand il y en a un ; sinon EN DIFFÉRÉ, le cœur disant quoi annoncer
//! (`additions`). Ce que seul le serveur sait faire (tendances, titres hors
//! bibliothèque, relais et aperçu des bandes-annonces) se lit dans `FEATURES`.

pub mod additions;
pub mod additions_format;
pub mod door_additions;
pub mod door_cold;
pub mod door_people;
pub mod door_reco;
pub mod door_trailers;
pub mod features;
pub mod guide;
pub mod online_extras;
pub mod platform_families;
pub mod preview;
pub mod preview_panel;
#[cfg(test)]
mod preview_panel_tests;
pub mod reco_banner;
pub mod reco_compose;
#[cfg(test)]
mod reco_compose_tests;
pub mod reco_direct;
pub mod reco_dismiss;
#[cfg(test)]
mod reco_dismiss_tests;
pub mod reco_fetch;
pub mod reco_filters;
pub mod reco_gate;
pub mod reco_match;
pub mod reco_page;
pub mod reco_people;
pub mod reco_people_direct;
#[cfg(test)]
mod reco_people_tests;
pub mod reco_query;
pub mod reco_reason;
pub mod reco_spotlight;
pub mod reco_titles;
pub mod reco_view;
mod reco_view_card;
pub mod reco_visit;
pub mod reco_why;
pub mod refine;
pub mod screen_door;
#[cfg(test)]
mod screen_door_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_additions;
#[cfg(test)]
mod tests_people_direct;
#[cfg(test)]
mod tests_trailers;
#[cfg(test)]
mod tests_trailers_direct;
#[cfg(test)]
mod tests_trailers_online;
pub mod time_budget;
pub mod trailer_audio;
pub mod trailer_catalog;
pub mod trailer_dailymotion;
pub mod trailer_hint;
pub mod trailer_library;
pub mod trailer_library_catalog;
pub mod trailer_list;
pub mod trailer_master;
pub mod trailer_master_audio;
pub mod trailer_master_render;
#[cfg(test)]
mod trailer_master_tests;
pub mod trailer_preview;
pub mod trailer_preview_direct;
pub mod trailer_preview_settings;
pub mod trailer_preview_start;
#[cfg(test)]
mod trailer_preview_tests;
pub mod trailer_preview_title;
pub mod trailer_preview_warm;
#[cfg(test)]
mod trailer_preview_warm_tests;
pub mod trailer_preview_warm_titles;
#[cfg(test)]
mod trailer_preview_warm_titles_tests;
pub mod trailer_rank;
pub mod trailer_report;
#[cfg(test)]
mod trailer_rules_tests;
pub mod trailer_show;
#[cfg(test)]
mod trailer_show_tests;
pub mod trailer_step;
pub mod trailer_stream;
pub mod trailer_stream_direct;
pub mod trailer_subtitles;
pub mod trailer_target;
mod trailer_youtube_id;
pub mod trailers;
pub mod youtube;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
pub use additions::MIGRATIONS;
use door_additions::{DiscoveryAdditionsAnswer, DiscoveryAdditionsIntent};
use door_cold::{DiscoveryColdAnswer, DiscoveryColdIntent};
use door_people::{DiscoveryPeopleAnswer, DiscoveryPeopleIntent};
use door_reco::{DiscoveryRecoAnswer, DiscoveryRecoIntent};
use door_trailers::{DiscoveryTrailersAnswer, DiscoveryTrailersIntent};
pub use features::FEATURES;
use preview::door::{PreviewAnswer, PreviewIntent};
use refine::door::{RefineAnswer, RefineIntent};
use screen_door::{DiscoveryScreenAnswer, DiscoveryScreenIntent};
use time_budget::door::{TimeBudgetAnswer, TimeBudgetIntent};

/// Ce qu'un client demande à ce domaine.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum DiscoveryIntent {
    Reco(DiscoveryRecoIntent),
    Additions(DiscoveryAdditionsIntent),
    Preview(PreviewIntent),
    Refine(RefineIntent),
    Trailers(DiscoveryTrailersIntent),
    Cold(DiscoveryColdIntent),
    TimeBudget(TimeBudgetIntent),
    People(DiscoveryPeopleIntent),
    Screen(DiscoveryScreenIntent),
}

/// Ce que ce domaine répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum DiscoveryAnswer {
    Reco(DiscoveryRecoAnswer),
    Additions(DiscoveryAdditionsAnswer),
    Preview(PreviewAnswer),
    Refine(RefineAnswer),
    Trailers(DiscoveryTrailersAnswer),
    Cold(DiscoveryColdAnswer),
    TimeBudget(TimeBudgetAnswer),
    People(DiscoveryPeopleAnswer),
    Screen(DiscoveryScreenAnswer),
}

/// Ce que ce domaine dit de lui-même, sans qu'on le lui demande.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum DiscoveryEvent {}

pub async fn handle(context: &CoreContext, intent: DiscoveryIntent) -> Result<DiscoveryAnswer, Refusal> {
    Ok(match intent {
        DiscoveryIntent::Reco(intent) => DiscoveryAnswer::Reco(door_reco::handle(context, intent).await?),
        DiscoveryIntent::Additions(intent) => {
            DiscoveryAnswer::Additions(door_additions::handle(context, intent).await?)
        }
        DiscoveryIntent::Preview(intent) => DiscoveryAnswer::Preview(preview::door::handle(intent)),
        DiscoveryIntent::Refine(intent) => DiscoveryAnswer::Refine(refine::door::handle(context, intent).await?),
        DiscoveryIntent::Trailers(intent) => DiscoveryAnswer::Trailers(door_trailers::handle(context, intent).await?),
        DiscoveryIntent::Cold(intent) => DiscoveryAnswer::Cold(door_cold::handle(context, intent).await?),
        DiscoveryIntent::TimeBudget(intent) => {
            DiscoveryAnswer::TimeBudget(time_budget::door::handle(context, intent).await?)
        }
        DiscoveryIntent::People(intent) => DiscoveryAnswer::People(door_people::handle(context, intent).await?),
        DiscoveryIntent::Screen(intent) => DiscoveryAnswer::Screen(screen_door::handle(intent)),
    })
}
