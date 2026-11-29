//! Ce que le lecteur DIT à la coquille à chaque pas : ses faits (position,
//! état du moteur, passages, réglages du compte, séance Watch Together) et,
//! parfois, un geste de l'utilisateur. Rien n'y est décidé : le cœur lit.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::playback::segments::{ResolvedSegment, SegmentType};

/// Les faits du lecteur, tels qu'il les voit à cet instant.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackOverlayFacts {
    #[serde(default)]
    #[ts(optional = nullable)]
    pub item_id: Option<String>,
    pub is_episode: bool,
    pub has_next_episode: bool,
    /// Position AFFICHÉE par le lecteur, en secondes, décalages de flux
    /// appliqués ; `null` : pas encore connue (le `NaN` d'un lecteur web).
    #[ts(type = "number | null")]
    pub position_seconds: Option<f64>,
    /// Durée du média en secondes ; `null` : pas encore connue.
    #[ts(type = "number | null")]
    pub duration_seconds: Option<f64>,
    pub has_started: bool,
    pub playback_ended: bool,
    pub segments: Vec<ResolvedSegment>,
    /// Durée du contrat des passages (ms) ; à défaut, `durationSeconds` fait foi.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub runtime_ms: Option<f64>,
    /// La bibliothèque du titre — seulement pour les règles « avant la fin » ciblées.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub library_id: Option<String>,
    /// Une séance Watch Together est active sur CE média.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub group_session: Option<bool>,
    /// En séance : le décompte de saut armé par le serveur pour ce passage.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub group_skip: Option<PlaybackOverlayGroupSkip>,
    /// En séance : la salle n'est pas « tous prêts ».
    #[serde(default)]
    #[ts(optional = nullable)]
    pub group_skip_held: Option<bool>,
    /// Pendant un défilement à la télécommande, rien ne paraît.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub scrubbing: Option<bool>,
    /// Les contrôles du lecteur sont-ils à l'écran ? (absent : pas d'habillage connu)
    #[serde(default)]
    #[ts(optional = nullable)]
    pub controls_visible: Option<bool>,
    /// Les réglages de lecture du compte, tels que l'app les tient : lus avec
    /// tolérance (un champ illisible retombe sur son défaut).
    #[ts(type = "unknown")]
    pub settings: Value,
    /// Le lecteur propose-t-il ses sauts à la salle (Watch Together) ?
    #[serde(default)]
    pub proposes_skip: bool,
}

/// En séance, le décompte que le serveur a armé pour un passage.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackOverlayGroupSkip {
    pub segment_type: SegmentType,
    pub countdown_seconds: f64,
}

/// Un geste de l'utilisateur (ou d'un membre de la salle) sur l'habillage.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlaybackOverlayGesture {
    /// La croix de l'habillage courant (celui que le cœur a rendu en dernier).
    Dismiss,
    /// « Passer » : le saut du passage affiché, tout de suite.
    SkipNow,
    /// « Lire maintenant » de la carte de l'épisode suivant.
    PlayNow,
    /// Tue le minuteur de la suite SANS refuser la surface (noter depuis l'affiche).
    CancelNextCountdown,
    /// Watch Together : un membre a refusé ce passage.
    RemoteSegmentDismiss { segment_type: SegmentType },
    /// Watch Together : un membre a refusé la suite.
    RemoteNextDismiss,
}
