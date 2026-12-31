//! CE QUE L'ÉCRAN FAIT d'une bande-annonce : la lire, passer à la suivante, l'ouvrir ailleurs, fermer. PUR.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::trailer_stream::{RelayHeader, RelayStream, RelayedPlayback};
use super::trailer_subtitles::TrailerSubtitle;

/// Où en est la file, pour décider de la suite.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrailerPlace {
    pub index: usize,
    pub count: usize,
}

/// Ce que l'écran fait d'une vidéo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "step", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum TrailerStep {
    Play {
        stream: RelayStream,
        headers: Vec<RelayHeader>,
        subtitles: Vec<TrailerSubtitle>,
        /// La piste montrée au départ ; `null` : aucune.
        subtitle: Option<String>,
        /// Celle que le bouton « Sous-titres » allume ; `null` : pas de bouton.
        offered: Option<String>,
        /// La version qu'on ENTEND : un doublage par IA que le serveur a écarté ne se dit pas VF.
        version: Option<String>,
        /// Pas d'image au bout de ce temps : la lecture a échoué. Un lecteur peut attendre sans fin un flux qui se tait.
        patience_ms: u32,
    },
    /// Passer à la suivante.
    Next,
    /// L'ouvrir ailleurs (l'app YouTube), et fermer.
    Outside {
        url: String,
    },
    Close,
}

pub(super) const PATIENCE_MS: u32 = 15_000;

/// La vidéo est finie : la suivante ; au bout de la file, on ferme. PUR.
pub fn ended_step(place: TrailerPlace) -> TrailerStep {
    if place.index + 1 < place.count {
        TrailerStep::Next
    } else {
        TrailerStep::Close
    }
}

/// Après un échec (`trailerFailureStep`). `embed` : le serveur ne peut pas extraire YouTube en ce moment.
pub fn failure_step(playback: &RelayedPlayback, place: TrailerPlace, embed: bool) -> TrailerStep {
    let outside = match playback {
        RelayedPlayback::Youtube { yt_id } => Some(TrailerStep::Outside {
            url: format!("https://www.youtube.com/watch?v={yt_id}"),
        }),
        RelayedPlayback::Dailymotion { .. } => None,
    };
    if embed && let Some(outside) = outside {
        return outside;
    }
    if place.index + 1 < place.count {
        return TrailerStep::Next;
    }
    outside.unwrap_or(TrailerStep::Close)
}
