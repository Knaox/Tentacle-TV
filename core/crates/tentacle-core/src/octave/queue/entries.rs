//! Les ENTRÉES de la file : un `uid` neuf par entrée, et le battage —
//! `octave/queueEntries.ts`.

use super::QueueItem;
use crate::octave::js::base36;
use crate::octave::track::TrackRef;

/// Les compteurs d'`uid` : `q<n>` pour une entrée née d'un geste, `r<n>` pour
/// une entrée refaite d'une session reprise (jamais un `uid` d'une autre
/// exécution). Le TypeScript les tenait dans des variables de module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QueueUids {
    pub queue: u64,
    pub revive: u64,
}

impl QueueUids {
    pub fn next_uid(&mut self) -> String {
        self.queue += 1;
        format!("q{}", base36(self.queue))
    }

    pub fn next_revived(&mut self) -> String {
        self.revive += 1;
        format!("r{}", base36(self.revive))
    }
}

/// Tirage injecté : rend un réel dans [0, 1).
pub type Random<'a> = &'a mut dyn FnMut() -> f64;

pub fn wrap_tracks(tracks: &[TrackRef], uids: &mut QueueUids) -> Vec<QueueItem> {
    tracks
        .iter()
        .map(|track| QueueItem {
            uid: uids.next_uid(),
            track: track.clone(),
            suggested: track
                .field(crate::octave::continuation::enrich::SUGGESTION_FIELD)
                .is_some(),
        })
        .collect()
}

/// Fisher-Yates, sur une copie.
pub fn shuffled<T: Clone>(list: &[T], random: Random<'_>) -> Vec<T> {
    let mut out = list.to_vec();
    for i in (1..out.len()).rev() {
        // Un tirage hors [0, 1) (jamais vu) ne sort pas de la liste.
        let j = ((random() * (i as f64 + 1.0)).floor().max(0.0) as usize).min(i);
        out.swap(i, j);
    }
    out
}
