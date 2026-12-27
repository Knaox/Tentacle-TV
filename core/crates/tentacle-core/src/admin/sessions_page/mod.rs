//! Admin › Sessions en direct, la PAGE (`AdminSessions.tsx`) : l'instantané
//! de `GET /api/admin/sessions` habillé pour l'écran — les lectures (titre,
//! explication, application, affiche), les salles de Watch Together, les
//! connectés sans lecture, les compteurs de l'en-tête, le décalage d'horloge
//! — et les gestes (pause, reprise, arrêt, message, arrêt d'une salle).

mod actions;
mod cards;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::session_rules::app::SessionApp;
use super::session_rules::explain::PlaybackExplanation;
use super::session_rules::feedback::TargetState;
use super::sessions::NowPlayingTitle;
use crate::context::CoreContext;
use crate::door::Refusal;

pub use actions::{SessionAction, SessionActionResult, session_action};
pub use cards::build_page;

/// Une lecture en cours, telle que sa carte la montre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminSessionCard")]
pub struct SessionCard {
    pub id: String,
    pub user_id: String,
    pub user_name: String,
    pub family_guest_of: Option<String>,
    pub app: SessionApp,
    /// « Tentacle Desktop 1.50.0 · … » en une ligne (l'infobulle).
    pub app_text: String,
    pub via_tentacle: bool,
    pub supports_remote_control: bool,
    pub is_paused: bool,
    pub position_ticks: f64,
    pub position_at: f64,
    pub run_time_ticks: Option<f64>,
    pub title: NowPlayingTitle,
    /// L'année d'un film, ou « Artistes · Album » d'une écoute.
    pub subline: Option<String>,
    pub listening: bool,
    pub artwork: Option<String>,
    /// L'image LARGE du titre (téléphone et tablette) ; `None` pour une écoute ou un titre hors de la bibliothèque.
    pub scene: Option<String>,
    /// La photo du compte ; `None` : il n'en a pas.
    pub face: Option<String>,
    pub from_extension: bool,
    pub offers_message: bool,
    /// `direct`, `remux`, `audio`, `video`, `pending`.
    pub delivery: String,
    pub explanation: PlaybackExplanation,
    /// Pourcentage du transcodage (un entier), hors lecture directe.
    pub completion: Option<u32>,
    /// « H.264 · 360p · AAC · 2.0 · ENG ».
    pub source_line: Option<String>,
}

/// Un connecté qui ne lit rien.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminIdleSession")]
pub struct IdleSession {
    pub id: String,
    pub user_name: String,
    pub face: Option<String>,
    pub family_guest_of: Option<String>,
    pub app: SessionApp,
    pub via_tentacle: bool,
    pub supports_remote_control: bool,
    /// « il y a 3 minutes » (secondes, minutes, heures — `IdleSessions.tsx`).
    pub last_active: String,
}

/// Un membre d'une salle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminGroupMember")]
pub struct GroupMember {
    pub user_id: String,
    pub user_name: String,
    pub is_host: bool,
    /// `notInPlayback`, `buffering`, `drift`, `inSync` (clés de l'espace `sessions`).
    pub status: String,
    pub drift_ms: Option<i64>,
    /// La photo du compte, quand sa session est reconnue.
    pub face: Option<String>,
    /// Lit sans session reconnue.
    pub no_session: bool,
    pub app: Option<SessionApp>,
    pub delivery: Option<String>,
}

/// Une salle de Watch Together.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminGroupCard")]
pub struct GroupCard {
    pub group_id: String,
    pub is_paused: bool,
    pub position_ticks: f64,
    pub position_at: f64,
    pub run_time_ticks: Option<f64>,
    pub title: Option<NowPlayingTitle>,
    pub artwork: Option<String>,
    pub scene: Option<String>,
    pub members: Vec<GroupMember>,
    /// Personne n'y lit et le serveur ferme une telle salle (`sessions.groupChat`).
    pub closing: bool,
}

/// La page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminSessionsPage")]
pub struct SessionsPage {
    pub playing: Vec<SessionCard>,
    pub groups: Vec<GroupCard>,
    pub idle: Vec<IdleSession>,
    /// Les compteurs de l'en-tête, dans l'ordre (`direct` … `pending`), ceux qui valent 0 compris.
    pub counts: Vec<(String, u32)>,
    /// Horloge du serveur moins la nôtre (ms).
    pub clock_offset_ms: f64,
    /// Ce que l'instantané dit de chaque cible (session ou salle), pour le retour des commandes.
    pub targets: Vec<(String, TargetState)>,
    /// Le serveur dépose le message d'une salle dans son CHAT (`sessions.groupChat`).
    pub group_chat: bool,
}

/// `admin.sessionsPage` — l'instantané relu, habillé.
pub async fn read_sessions_page(context: &CoreContext, locale: &str) -> Result<SessionsPage, Refusal> {
    let raw: Value = context.tentacle()?.get("/api/admin/sessions").await?;
    let jellyfin = context.jellyfin().ok();
    Ok(build_page(
        &raw,
        &cards::PageContext {
            locale,
            now: context.now_ms() as f64,
            session_states: context.capabilities.server_has("admin.sessionStates"),
            group_chat: context.capabilities.server_has("sessions.groupChat"),
            jellyfin: jellyfin.as_ref(),
        },
    ))
}
