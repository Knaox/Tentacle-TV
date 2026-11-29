//! Sur la porte : le SUIVI DE LECTURE envoyé à Jellyfin, réseau compris — le
//! début, le battement, le saut, l'arrêt, et la file persistée des rapports.
//!
//! Dans les deux modes : les requêtes partent par le client de la session, en
//! direct (jeton du compte) ou par le proxy du serveur Tentacle. Un envoi raté
//! n'est jamais un refus : le geste répond, et dit ce qui est parti.
//!
//! Le client ne fait que DIRE ce que fait son lecteur (les appels de
//! `usePlaybackReporting`) ; le cœur tient la lecture en cours, son battement
//! et la file (`tracking::reporter`). Ce qu'il ne porte pas encore — le canal
//! de session, les balises de fermeture de page — reste à l'hôte : les bords
//! lui sont rendus.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::tracking::{
    OutboxFlushResult, TrackingDescribeOutcome, TrackingPlaybackProps, TrackingPositionUpdate, TrackingSeekOutcome,
    TrackingStartOutcome, TrackingStopOutcome, reporter,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackReportsIntent {
    /// Le lecteur se décrit : au montage, puis à chaque changement (titre,
    /// source, session de lecture, pistes). Un titre qui change en pleine
    /// lecture arrête l'ancienne (`/Sessions/Playing/Stopped`).
    #[serde(rename = "reportPlayback")]
    ReportPlayback { playback: Box<TrackingPlaybackProps> },
    /// La lecture commence : `/Sessions/Playing`, puis un battement
    /// (`/Sessions/Playing/Progress`) toutes les dix secondes. `playback` : la
    /// description, si elle n'a pas déjà été donnée.
    #[serde(rename = "reportStart", rename_all = "camelCase")]
    ReportStart {
        #[serde(default)]
        #[ts(optional = nullable)]
        playback: Option<Box<TrackingPlaybackProps>>,
        #[serde(default)]
        #[ts(optional = nullable)]
        initial_position_seconds: Option<f64>,
    },
    /// La position du lecteur (au fil de l'eau). Rien ne part : le prochain
    /// battement la porte ; la file persistée la note. La réponse dit le bord
    /// (pause, reprise, saut) pour l'hôte qui tient le canal de session.
    /// `seconds` nul : une position que le lecteur ne connaît pas (`NaN`).
    #[serde(rename = "reportPosition", rename_all = "camelCase")]
    ReportPosition {
        #[serde(default)]
        #[ts(optional = nullable)]
        seconds: Option<f64>,
        is_paused: bool,
    },
    /// Un saut : le rapport de position part aussitôt, le battement repart.
    #[serde(rename = "reportSeek", rename_all = "camelCase")]
    ReportSeek {
        #[serde(default)]
        #[ts(optional = nullable)]
        seconds: Option<f64>,
        is_paused: bool,
    },
    /// La lecture s'arrête : l'encodage est arrêté, l'arrêt noté dans la file
    /// puis posté (`/Sessions/Playing/Stopped`), et retiré une fois pris.
    #[serde(rename = "reportStop")]
    ReportStop,
    /// Arrête le transcodage de la lecture en cours, ou celui qu'on nomme.
    #[serde(rename = "killTranscode", rename_all = "camelCase")]
    KillTranscode {
        #[serde(default)]
        #[ts(optional = nullable)]
        play_session_id: Option<String>,
    },
    /// Active la file persistée des rapports (`tentacle_playback_outbox`), ou
    /// la coupe. Coupée tant qu'on ne la demande pas, comme aujourd'hui.
    #[serde(rename = "configureReportOutbox")]
    ConfigureReportOutbox { enabled: bool },
    /// Vide la file : au lancement, au retour au premier plan, au retour du
    /// réseau. Un rapport périmé ne part jamais.
    #[serde(rename = "flushReports")]
    FlushReports,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackReportsAnswer {
    #[serde(rename = "reportPlayback")]
    ReportPlayback(TrackingDescribeOutcome),
    #[serde(rename = "reportStart")]
    ReportStart(TrackingStartOutcome),
    #[serde(rename = "reportPosition")]
    ReportPosition(TrackingPositionUpdate),
    #[serde(rename = "reportSeek")]
    ReportSeek(TrackingSeekOutcome),
    #[serde(rename = "reportStop")]
    ReportStop(TrackingStopOutcome),
    /// Vrai : Jellyfin a pris l'ordre.
    #[serde(rename = "killTranscode")]
    KillTranscode(bool),
    /// L'état de la file après le geste.
    #[serde(rename = "configureReportOutbox")]
    ConfigureReportOutbox(bool),
    #[serde(rename = "flushReports")]
    FlushReports(OutboxFlushResult),
}

/// Une position que le JSON n'a pas su porter (`NaN` s'y écrit `null`).
fn seconds_of(seconds: Option<f64>) -> f64 {
    seconds.unwrap_or(f64::NAN)
}

pub async fn handle(context: &CoreContext, intent: PlaybackReportsIntent) -> Result<PlaybackReportsAnswer, Refusal> {
    use PlaybackReportsAnswer as A;
    use PlaybackReportsIntent as I;
    Ok(match intent {
        I::ReportPlayback { playback } => A::ReportPlayback(reporter::describe(context, &playback).await),
        I::ReportStart {
            playback,
            initial_position_seconds,
        } => A::ReportStart(reporter::start(context, playback.as_deref(), initial_position_seconds).await),
        I::ReportPosition { seconds, is_paused } => {
            A::ReportPosition(reporter::position(context, seconds_of(seconds), is_paused).await)
        }
        I::ReportSeek { seconds, is_paused } => {
            A::ReportSeek(reporter::seek(context, seconds_of(seconds), is_paused).await)
        }
        I::ReportStop => A::ReportStop(reporter::stop(context).await),
        I::KillTranscode { play_session_id } => {
            A::KillTranscode(reporter::kill_transcode(context, play_session_id.as_deref()).await)
        }
        I::ConfigureReportOutbox { enabled } => A::ConfigureReportOutbox(reporter::configure_outbox(context, enabled)),
        I::FlushReports => A::FlushReports(reporter::flush_outbox(context).await),
    })
}
