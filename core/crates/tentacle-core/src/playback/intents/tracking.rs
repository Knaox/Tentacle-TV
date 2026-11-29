//! Sur la porte : les VIGNETTES de la barre de lecture et le SUIVI — reprise,
//! heure de fin, arrêt projeté, relance à froid.
//!
//! L'état de visionnage, l'épisode suivant et la saison affichée sont sur la
//! porte de la BIBLIOTHÈQUE (`library.*`, axe 2) : une règle, une entrée.
//!
//! Les rapports à Jellyfin (début, battement, arrêt) et leur file persistée
//! tiennent un état d'une lecture à l'autre et parlent au réseau : ils ont
//! leur sujet, `reports.rs`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::door::Refusal;
use crate::playback::tracking::{
    self, ColdStartLanding, PlaybackOwner, ResumeState, TrackingItem, TrackingServerVerdict, TrackingStopInput,
    TrackingStopMark, TrackingStopProjection, TrackingUserData, TrackingUserDataPatch,
};
use crate::playback::trickplay::{
    self, PlaybackTrickplayInfo, TrickplayManifest, TrickplayResumeSprite, TrickplaySelection, TrickplayTileCoords,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackTrackingIntent {
    /// La tuile de la planche de vignettes à cet instant.
    #[serde(rename = "trickplayTile", rename_all = "camelCase")]
    TrickplayTile {
        position_ms: f64,
        info: PlaybackTrickplayInfo,
    },
    /// La largeur de vignettes à prendre dans ce que Jellyfin a fabriqué.
    #[serde(rename = "pickTrickplayWidth", rename_all = "camelCase")]
    PickTrickplayWidth {
        #[serde(default)]
        #[ts(optional = nullable)]
        manifest: Option<TrickplayManifest>,
        #[serde(default)]
        #[ts(optional = nullable)]
        media_source_id: Option<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        preferred: Option<f64>,
    },
    /// La vignette de l'instant de reprise (l'image d'une carte « Reprendre »).
    #[serde(rename = "resumeSprite", rename_all = "camelCase")]
    ResumeSprite {
        #[serde(default)]
        #[ts(optional = nullable)]
        manifest: Option<TrickplayManifest>,
        position_ticks: f64,
        #[serde(default)]
        #[ts(optional = nullable)]
        media_source_id: Option<String>,
    },
    /// Où reprendre ce titre, et ce qu'il en reste.
    #[serde(rename = "resumeState")]
    ResumeState { item: Box<TrackingItem> },
    /// L'heure de fin si on lance maintenant.
    #[serde(rename = "playbackEndsAt", rename_all = "camelCase")]
    PlaybackEndsAt { item: Box<TrackingItem>, now_ms: f64 },
    /// Ce qu'un arrêt va écrire chez Jellyfin, dit AVANT sa réponse.
    #[serde(rename = "projectStop")]
    ProjectStop { stop: Box<TrackingStopInput> },
    /// Le correctif des données du titre que cette projection annonce.
    #[serde(rename = "projectionPatch", rename_all = "camelCase")]
    ProjectionPatch {
        projection: TrackingStopProjection,
        runtime_ticks: f64,
    },
    /// La réponse du serveur confirme-t-elle l'arrêt, ou est-elle en retard ?
    #[serde(rename = "judgeServerUserData")]
    JudgeServerUserData {
        stop: TrackingStopMark,
        data: TrackingUserData,
    },
    /// Au lancement à froid : rouvrir la fiche du titre qu'on regardait ?
    /// `raw` est le marqueur relu du stockage (`PLAYBACK_MARKER_KEY`).
    #[serde(rename = "coldStartLanding", rename_all = "camelCase")]
    ColdStartLanding {
        #[serde(default)]
        #[ts(optional = nullable)]
        raw: Option<String>,
        now_ms: f64,
        #[serde(default)]
        #[ts(optional = nullable)]
        owner: Option<PlaybackOwner>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackTrackingAnswer {
    #[serde(rename = "trickplayTile")]
    TrickplayTile(TrickplayTileCoords),
    #[serde(rename = "pickTrickplayWidth")]
    PickTrickplayWidth(Option<TrickplaySelection>),
    #[serde(rename = "resumeSprite")]
    ResumeSprite(Option<TrickplayResumeSprite>),
    #[serde(rename = "resumeState")]
    ResumeState(Option<ResumeState>),
    #[serde(rename = "playbackEndsAt")]
    PlaybackEndsAt(Option<f64>),
    #[serde(rename = "projectStop")]
    ProjectStop(Option<TrackingStopProjection>),
    #[serde(rename = "projectionPatch")]
    ProjectionPatch(TrackingUserDataPatch),
    #[serde(rename = "judgeServerUserData")]
    JudgeServerUserData(TrackingServerVerdict),
    #[serde(rename = "coldStartLanding")]
    ColdStartLanding(Box<ColdStartLanding>),
}

pub fn handle(intent: PlaybackTrackingIntent) -> Result<PlaybackTrackingAnswer, Refusal> {
    Ok(match intent {
        PlaybackTrackingIntent::TrickplayTile { position_ms, info } => {
            PlaybackTrackingAnswer::TrickplayTile(trickplay::get_trickplay_tile(position_ms, &info))
        }
        PlaybackTrackingIntent::PickTrickplayWidth {
            manifest,
            media_source_id,
            preferred,
        } => PlaybackTrackingAnswer::PickTrickplayWidth(trickplay::pick_best_trickplay_width(
            manifest.as_ref(),
            media_source_id.as_deref(),
            preferred,
        )),
        PlaybackTrackingIntent::ResumeSprite {
            manifest,
            position_ticks,
            media_source_id,
        } => PlaybackTrackingAnswer::ResumeSprite(trickplay::resolve_resume_sprite(
            manifest.as_ref(),
            position_ticks,
            media_source_id.as_deref(),
        )),
        PlaybackTrackingIntent::ResumeState { item } => {
            PlaybackTrackingAnswer::ResumeState(tracking::resume_state(&item))
        }
        PlaybackTrackingIntent::PlaybackEndsAt { item, now_ms } => {
            PlaybackTrackingAnswer::PlaybackEndsAt(tracking::playback_ends_at(&item, now_ms))
        }
        PlaybackTrackingIntent::ProjectStop { stop } => {
            PlaybackTrackingAnswer::ProjectStop(tracking::project_stop(&stop))
        }
        PlaybackTrackingIntent::ProjectionPatch {
            projection,
            runtime_ticks,
        } => PlaybackTrackingAnswer::ProjectionPatch(tracking::projection_patch(&projection, runtime_ticks)),
        PlaybackTrackingIntent::JudgeServerUserData { stop, data } => {
            PlaybackTrackingAnswer::JudgeServerUserData(tracking::judge_server_user_data(&stop, &data))
        }
        PlaybackTrackingIntent::ColdStartLanding { raw, now_ms, owner } => {
            let marker = tracking::read_playback_marker(raw.as_deref());
            PlaybackTrackingAnswer::ColdStartLanding(Box::new(tracking::cold_start_landing(
                marker.as_ref(),
                now_ms,
                owner.as_ref(),
            )))
        }
    })
}
