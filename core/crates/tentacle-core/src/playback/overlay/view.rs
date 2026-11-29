//! Ce que la coquille RÉPOND au lecteur : l'habillage à montrer, la durée des
//! glissières de décompte, les passages en sourdine, et les gestes que le
//! lecteur doit jouer lui-même (un saut, l'épisode suivant, la sortie…).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::playback::segments::{PlayerOverlay, SegmentType};

/// La vue de la coquille après un pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackOverlayView {
    /// UN habillage à la fois (bouton de saut, carte, pilule, affiche de fin).
    pub overlay: PlayerOverlay,
    /// Les durées totales des glissières de décompte.
    pub countdown_totals: PlaybackOverlayTotals,
    /// Les passages mis en sourdine pour cette lecture, et d'où.
    pub muted_segments: Vec<PlaybackOverlayMuted>,
    /// Ce que le lecteur doit faire, dans l'ordre.
    pub effects: Vec<PlaybackOverlayEffect>,
    /// Dans combien de millisecondes redonner ses faits : 250 pendant un
    /// décompte, 1 000 sinon.
    pub frame_in_ms: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackOverlayTotals {
    pub skip_ms: f64,
    pub next_ms: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackOverlayMuted {
    pub segment_type: SegmentType,
    /// La position (ms) du refus : revenir derrière elle le lève.
    pub at_ms: f64,
}

/// Un geste que le lecteur joue lui-même : la coquille ne touche jamais au moteur.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlaybackOverlayEffect {
    /// Aller à cette position (ms de média).
    Seek { to_ms: f64 },
    /// Lancer l'épisode suivant.
    NextEpisode,
    /// Plus rien à proposer : sortir du lecteur.
    EndOfPlayback,
    /// Watch Together : dire à la salle qu'on a refusé ce passage.
    SegmentDismissNotify { segment_type: SegmentType },
    /// Watch Together : dire à la salle qu'on a refusé la suite.
    NextDismissNotify,
    /// Watch Together : proposer à la salle le saut d'un passage (le serveur
    /// arme UN décompte, dédupliqué par passage).
    SkipPropose {
        segment_type: SegmentType,
        is_episode: bool,
        segment_start_ms: f64,
        to_ms: f64,
    },
}
