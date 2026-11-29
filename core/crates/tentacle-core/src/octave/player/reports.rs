//! Les RAPPORTS d'écoute — `octave/playbackReports.ts` : un titre de la
//! bibliothèque se rapporte à Jellyfin (début, progression toutes les 15 s,
//! pause, arrêt) ; un titre d'extension écouté au bout se dit à l'extension.

use serde_json::Value;

use super::Effect;
use crate::octave::track::TrackRef;

const PROGRESS_EVERY_MS: f64 = 15_000.0;
const COMPLETED_RATIO: f64 = 0.9;

#[derive(Default)]
pub struct Reporter {
    active: Option<TrackRef>,
    last_progress_at: f64,
    /// Une pause a été dite : la reprise se dit au premier son.
    paused_reported: bool,
}

/// L'élément Jellyfin d'un titre de la bibliothèque.
fn library_id(track: &TrackRef) -> Option<String> {
    let id = track.text("jellyfinId").filter(|id| !id.is_empty())?;
    (track.text("availability") == Some("library")).then(|| id.to_owned())
}

fn report(item_id: String, position_ms: f64, event: &'static str, completed: Option<bool>) -> Effect {
    Effect::Report {
        item_id,
        position_ms,
        event,
        completed,
    }
}

impl Reporter {
    pub fn started(&mut self, track: &TrackRef, position_ms: f64, now_ms: f64, fx: &mut Vec<Effect>) {
        if self.active.as_ref().is_some_and(|active| active.key() == track.key()) {
            return;
        }
        self.active = Some(track.clone());
        self.paused_reported = false;
        self.last_progress_at = now_ms;
        if let Some(item_id) = library_id(track) {
            fx.push(report(item_id, position_ms, "start", None));
        }
    }

    pub fn progress(&mut self, position_ms: f64, now_ms: f64, fx: &mut Vec<Effect>) {
        let Some(item_id) = self.active.as_ref().and_then(library_id) else {
            return;
        };
        if !self.paused_reported && now_ms - self.last_progress_at < PROGRESS_EVERY_MS {
            return;
        }
        self.paused_reported = false;
        self.last_progress_at = now_ms;
        fx.push(report(item_id, position_ms, "progress", None));
    }

    pub fn paused(&mut self, position_ms: f64, fx: &mut Vec<Effect>) {
        if let Some(item_id) = self.active.as_ref().and_then(library_id) {
            self.paused_reported = true;
            fx.push(report(item_id, position_ms, "pause", None));
        }
    }

    pub fn stopped(&mut self, position_ms: f64, duration_ms: Option<&Value>, fx: &mut Vec<Effect>) {
        let Some(track) = self.active.take() else {
            return;
        };
        let duration = duration_ms.and_then(Value::as_f64);
        let completed = duration.is_some_and(|duration| duration > 0.0 && position_ms >= duration * COMPLETED_RATIO);
        match library_id(&track) {
            Some(item_id) => fx.push(report(item_id, position_ms, "stop", Some(completed))),
            None if completed && track.truthy("external") => fx.push(Effect::ExternalPlayed(track)),
            None => {}
        }
    }
}
