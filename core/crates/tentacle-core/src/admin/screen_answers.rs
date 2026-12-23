//! Ce que la porte rend aux PAGES d'administration (`screen_door.rs`). ⚠️ Ces noms traversent la porte.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::user_sheet::NamedLibrary;
use super::user_sheet::family_group::FamilySummaryPart;
use super::user_sheet::summary::SummaryPart;

/// Une lecture en cours, telle que l'instantané la donne.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminLivePositionAsk {
    pub position_ticks: f64,
    /// L'heure (du serveur) où elle a été relevée.
    pub position_at: f64,
    pub is_paused: bool,
    #[serde(default)]
    pub run_time_ticks: Option<f64>,
}

/// La position à l'instant demandé, et son minutage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminLivePosition {
    pub ticks: f64,
    pub text: String,
}

/// Les bornes d'une invitation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminInviteLimits {
    pub max_uses: u32,
    pub expiry_hours: u32,
}

/// Des débits convertis, dans l'ordre demandé.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminBitrates {
    /// Les Mbit/s affichés des `bits` donnés (0 : sans limite).
    pub mbps: Vec<f64>,
    /// Les bits par seconde des `mbps` donnés.
    pub bits: Vec<f64>,
}

/// Un droit de la rubrique « Famille » : le réglage, ce qui vaut, et pourquoi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminFamilyRight {
    pub key: String,
    /// `inherit`, `allow` ou `deny`.
    pub value: String,
    pub allowed: bool,
    /// Le défaut que « Par défaut (…) » rappelle.
    pub inherits: bool,
    /// Une clé de `familyWeb:accountRights.*` ; `null` : rien à ajouter.
    pub note: Option<String>,
}

/// La place du compte dans une famille (`owner`, `member`, `parent`, `guest`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminFamilyPlace {
    pub key: String,
    pub owner: String,
}

/// La rubrique « Famille » de la fiche d'un compte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminAccountFamily {
    /// Un invité ne se règle pas.
    pub editable: bool,
    pub place: Option<AdminFamilyPlace>,
    pub restricted_by: Option<String>,
    pub summary: Vec<FamilySummaryPart>,
    pub rights: Vec<AdminFamilyRight>,
    /// Les positions d'un droit, dans l'ordre.
    pub choices: Vec<String>,
}

/// La rubrique « Octave » de la fiche d'un compte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AdminAccountOctave {
    pub music_libraries: Vec<NamedLibrary>,
    pub summary: Vec<SummaryPart>,
    /// Le plafond de débit à distance ; `null` : sans limite.
    pub bitrate_mbps: Option<f64>,
}
