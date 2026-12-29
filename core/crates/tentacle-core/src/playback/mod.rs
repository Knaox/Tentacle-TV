//! LA LECTURE — axe 3 : capacités des moteurs, plan de flux, passages, vignettes, suivi de lecture, épisode suivant.
//!
//! Chaque règle est le portage À L'IDENTIQUE de sa règle TypeScript, prouvé
//! par les cas communs de `core/parity/playback/`. Un sous-dossier par
//! sujet : `engines` (ce que chaque moteur décode), `plan` (ce qu'on demande
//! à Jellyfin), `device`, `quality`, `url`, `segments`, `tracks`,
//! `trickplay`, `tracking`, `recovery`, `problems` (les échecs par cause), `still_watching`, et `session`, qui les enchaîne. Ce fichier ne
//! porte que la face du domaine sur la porte.

pub mod address;
pub mod device;
#[cfg(test)]
mod door_bitrate_tests;
#[cfg(test)]
pub(crate) mod door_net_testing;
#[cfg(test)]
mod door_outage_parity_tests;
#[cfg(test)]
mod door_outage_tests;
#[cfg(test)]
mod door_problems_tests;
#[cfg(test)]
mod door_recovery_tests;
#[cfg(test)]
mod door_reports_flush_parity_tests;
#[cfg(test)]
mod door_reports_home_tests;
#[cfg(test)]
mod door_reports_outbox_tests;
#[cfg(test)]
mod door_reports_parity_tests;
#[cfg(test)]
mod door_reports_slow_store_tests;
#[cfg(test)]
mod door_reports_tests;
#[cfg(test)]
mod door_screen_tests;
#[cfg(test)]
mod door_segments_load_parity_tests;
#[cfg(test)]
mod door_segments_load_tests;
#[cfg(test)]
mod door_segments_tests;
#[cfg(test)]
mod door_still_watching_parity_tests;
#[cfg(test)]
mod door_still_watching_tests;
#[cfg(test)]
mod door_still_watching_trial_tests;
#[cfg(test)]
pub(crate) mod door_testing;
#[cfg(test)]
mod door_tests;
#[cfg(test)]
mod door_tracking_tests;
#[cfg(test)]
mod door_tracks_tests;
pub mod engines;
mod features;
pub mod intents;
pub mod js_number;
pub mod keep_awake;
pub mod open;
pub mod overlay;
pub mod plan;
pub mod problems;
pub mod profile;
pub mod quality;
pub mod recovery;
pub mod segments;
pub mod session;
pub mod still_watching;
pub mod tracking;
pub mod tracks;
pub mod trickplay;
pub mod url;
pub mod watch;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
pub use features::FEATURES;
use intents::address::{PlaybackAddressAnswer, PlaybackAddressIntent};
use intents::bitrate::{PlaybackBitrateAnswer, PlaybackBitrateIntent};
use intents::device::{PlaybackDeviceAnswer, PlaybackDeviceIntent};
use intents::open::{PlaybackOpenAnswer, PlaybackOpenIntent};
use intents::outage::{PlaybackOutageAnswer, PlaybackOutageIntent};
use intents::overlay::{PlaybackOverlayAnswer, PlaybackOverlayIntent};
use intents::plan::{PlaybackPlanAnswer, PlaybackPlanIntent};
use intents::problems::{PlaybackProblemsAnswer, PlaybackProblemsIntent};
use intents::quality::{PlaybackQualityAnswer, PlaybackQualityIntent};
use intents::recovery::{PlaybackRecoveryAnswer, PlaybackRecoveryIntent};
use intents::reports::{PlaybackReportsAnswer, PlaybackReportsIntent};
use intents::screen::{PlaybackScreenAnswer, PlaybackScreenIntent};
use intents::segments::{PlaybackSegmentsAnswer, PlaybackSegmentsIntent};
use intents::segments_load::{PlaybackSegmentsLoadAnswer, PlaybackSegmentsLoadIntent};
use intents::session::{PlaybackSessionAnswer, PlaybackSessionIntent};
use intents::still_watching::{PlaybackStillWatchingAnswer, PlaybackStillWatchingIntent};
use intents::tracking::{PlaybackTrackingAnswer, PlaybackTrackingIntent};
use intents::tracks::{PlaybackTracksAnswer, PlaybackTracksIntent};
use intents::watch::{PlaybackWatchAnswer, PlaybackWatchIntent};

/// Ce qu'un client demande à ce domaine : l'intention de l'un de ses sujets
/// (`intents/`). Le `type` suffit à la reconnaître.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum PlaybackIntent {
    // En boîte : la taille d'une intention de la porte ne dépend pas du sujet le plus lourd.
    Plan(Box<PlaybackPlanIntent>),
    Device(Box<PlaybackDeviceIntent>),
    Segments(Box<PlaybackSegmentsIntent>),
    Quality(Box<PlaybackQualityIntent>),
    Recovery(Box<PlaybackRecoveryIntent>),
    Tracks(Box<PlaybackTracksIntent>),
    Tracking(Box<PlaybackTrackingIntent>),
    Reports(Box<PlaybackReportsIntent>),
    SegmentsLoad(Box<PlaybackSegmentsLoadIntent>),
    Outage(Box<PlaybackOutageIntent>),
    StillWatching(Box<PlaybackStillWatchingIntent>),
    Bitrate(Box<PlaybackBitrateIntent>),
    Overlay(Box<PlaybackOverlayIntent>),
    Open(Box<PlaybackOpenIntent>),
    Address(Box<PlaybackAddressIntent>),
    Watch(Box<PlaybackWatchIntent>),
    Problems(Box<PlaybackProblemsIntent>),
    Screen(Box<PlaybackScreenIntent>),
    Session(Box<PlaybackSessionIntent>),
}

/// Ce que ce domaine répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum PlaybackAnswer {
    Plan(Box<PlaybackPlanAnswer>),
    Device(Box<PlaybackDeviceAnswer>),
    Segments(Box<PlaybackSegmentsAnswer>),
    Quality(Box<PlaybackQualityAnswer>),
    Recovery(Box<PlaybackRecoveryAnswer>),
    Tracks(Box<PlaybackTracksAnswer>),
    Tracking(Box<PlaybackTrackingAnswer>),
    Reports(Box<PlaybackReportsAnswer>),
    SegmentsLoad(Box<PlaybackSegmentsLoadAnswer>),
    Outage(Box<PlaybackOutageAnswer>),
    StillWatching(Box<PlaybackStillWatchingAnswer>),
    Bitrate(Box<PlaybackBitrateAnswer>),
    Overlay(Box<PlaybackOverlayAnswer>),
    Open(Box<PlaybackOpenAnswer>),
    Address(Box<PlaybackAddressAnswer>),
    Watch(Box<PlaybackWatchAnswer>),
    Problems(Box<PlaybackProblemsAnswer>),
    Screen(Box<PlaybackScreenAnswer>),
    Session(Box<PlaybackSessionAnswer>),
}

/// Ce que ce domaine dit de lui-même, sans qu'on le lui demande.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackEvent {
    /// L'image d'un lecteur est restée arrêtée après le retour de Jellyfin :
    /// son flux est à rouvrir (même position, mêmes pistes, nouvelle session).
    /// `log` : la ligne à écrire dans la console du lecteur.
    #[serde(rename = "outageGateReopen")]
    OutageGateReopen {
        gate: u32,
        reason: recovery::OutageReopenReason,
        log: String,
    },
    /// Le réglage de « Vous regardez encore ? » a changé : une écriture, la
    /// relecture du compte, un serveur qui ne déclare pas la fonction.
    #[serde(rename = "stillWatchingSettings")]
    StillWatchingSettings(still_watching::PlaybackStillWatchingView),
    /// L'essai de « Vous regardez encore ? » a été armé, a servi, a été
    /// abandonné, ou s'est éteint de lui-même.
    #[serde(rename = "stillWatchingTrial")]
    StillWatchingTrial(still_watching::PlaybackStillWatchingTrialView),
    /// La nouvelle mesure du débit demandée pour ce titre est terminée
    /// (réponse, échec ou délai) : il ne retient plus son flux.
    #[serde(rename = "itemBitrateSettled", rename_all = "camelCase")]
    ItemBitrateSettled { item_id: String },
    /// Une nouvelle de la séance de lecture `session` : le titre, l'état, un ordre au lecteur, un bouton de saut…
    #[serde(rename = "session")]
    Session {
        session: u32,
        news: Box<session::PlayerSessionNews>,
    },
    /// Un ordre au lecteur que l'app tient en natif : son code l'entend sans elle. ⚠️ Une ouverture porte le jeton.
    #[serde(rename = "player")]
    Player {
        session: u32,
        order: session::PlayerNativeOrder,
    },
    /// Ce que l'écran montre de ce lecteur.
    #[serde(rename = "motion")]
    Motion {
        session: u32,
        motion: session::PlayerMotion,
    },
}

pub async fn handle(context: &CoreContext, intent: PlaybackIntent) -> Result<PlaybackAnswer, Refusal> {
    Ok(match intent {
        PlaybackIntent::Plan(intent) => PlaybackAnswer::Plan(Box::new(intents::plan::handle(*intent)?)),
        PlaybackIntent::Device(intent) => PlaybackAnswer::Device(Box::new(intents::device::handle(*intent)?)),
        PlaybackIntent::Segments(intent) => PlaybackAnswer::Segments(Box::new(intents::segments::handle(*intent)?)),
        PlaybackIntent::Quality(intent) => PlaybackAnswer::Quality(Box::new(intents::quality::handle(*intent)?)),
        PlaybackIntent::Recovery(intent) => PlaybackAnswer::Recovery(Box::new(intents::recovery::handle(*intent)?)),
        PlaybackIntent::Tracks(intent) => PlaybackAnswer::Tracks(Box::new(intents::tracks::handle(*intent)?)),
        PlaybackIntent::Tracking(intent) => PlaybackAnswer::Tracking(Box::new(intents::tracking::handle(*intent)?)),
        PlaybackIntent::Reports(intent) => {
            PlaybackAnswer::Reports(Box::new(intents::reports::handle(context, *intent).await?))
        }
        PlaybackIntent::SegmentsLoad(intent) => {
            PlaybackAnswer::SegmentsLoad(Box::new(intents::segments_load::handle(context, *intent).await?))
        }
        PlaybackIntent::Outage(intent) => PlaybackAnswer::Outage(Box::new(intents::outage::handle(context, *intent)?)),
        PlaybackIntent::StillWatching(intent) => {
            PlaybackAnswer::StillWatching(Box::new(intents::still_watching::handle(context, *intent).await?))
        }
        PlaybackIntent::Bitrate(intent) => {
            PlaybackAnswer::Bitrate(Box::new(intents::bitrate::handle(context, *intent).await?))
        }
        PlaybackIntent::Overlay(intent) => {
            PlaybackAnswer::Overlay(Box::new(intents::overlay::handle(context, *intent)?))
        }
        PlaybackIntent::Open(intent) => PlaybackAnswer::Open(Box::new(intents::open::handle(context, *intent).await?)),
        PlaybackIntent::Address(intent) => {
            PlaybackAnswer::Address(Box::new(intents::address::handle(context, *intent)?))
        }
        PlaybackIntent::Watch(intent) => {
            PlaybackAnswer::Watch(Box::new(intents::watch::handle(context, *intent).await?))
        }
        PlaybackIntent::Problems(intent) => {
            let direct = context.session.mode() == Some(crate::session::SessionMode::Direct);
            PlaybackAnswer::Problems(Box::new(intents::problems::handle(*intent, direct)))
        }
        PlaybackIntent::Screen(intent) => PlaybackAnswer::Screen(Box::new(intents::screen::handle(*intent))),
        PlaybackIntent::Session(intent) => {
            PlaybackAnswer::Session(Box::new(intents::session::handle(context, *intent).await?))
        }
    })
}
