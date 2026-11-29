//! Les faits du lecteur LUS une fois par pas : réglages sains, position et
//! durée en millisecondes, l'entrée commune du candidat au saut et de
//! l'éligibilité — décrite une fois (`overlayFrame.ts`).

use crate::playback::js_number::js_round;
use crate::playback::segments::{
    AutoNextConfig, AutoNextEligibilityInput, PlaybackSettings, SkipCandidateInput, normalize_playback_settings,
};

use super::facts::PlaybackOverlayFacts;

pub(super) struct Frame<'a> {
    pub facts: &'a PlaybackOverlayFacts,
    pub settings: PlaybackSettings,
    /// `Math.round(positionSeconds * 1000)` — `NaN` tant que la position est inconnue.
    pub position_ms: f64,
    /// La durée du contrat, sinon celle du lecteur.
    pub runtime_ms: f64,
}

impl<'a> Frame<'a> {
    pub fn new(facts: &'a PlaybackOverlayFacts) -> Self {
        let seconds = |value: Option<f64>| value.unwrap_or(f64::NAN);
        let runtime_ms = match facts.runtime_ms {
            // `input.runtimeMs && input.runtimeMs > 0` : `NaN` et 0 retombent sur la durée.
            Some(ms) if ms > 0.0 => ms,
            _ => js_round(seconds(facts.duration_seconds) * 1000.0),
        };
        Self {
            facts,
            settings: normalize_playback_settings(&facts.settings),
            position_ms: js_round(seconds(facts.position_seconds) * 1000.0),
            runtime_ms,
        }
    }

    pub fn group_session(&self) -> bool {
        self.facts.group_session == Some(true)
    }

    pub fn scrubbing(&self) -> bool {
        self.facts.scrubbing == Some(true)
    }

    /// L'entrée du candidat au saut — et, augmentée, celle de l'éligibilité.
    pub fn candidate_input(&self) -> SkipCandidateInput {
        let facts = self.facts;
        SkipCandidateInput {
            segments: facts.segments.clone(),
            position_ms: self.position_ms,
            has_started: facts.has_started,
            is_episode: facts.is_episode,
            has_next_episode: facts.has_next_episode,
            settings: self.settings.clone(),
            // Watch Together : rien ne se saute avant « tous prêts ».
            group_hold: Some(self.group_session() && facts.group_skip_held == Some(true)),
        }
    }

    pub fn eligibility(&self, post_credits_claimed: bool) -> AutoNextEligibilityInput {
        AutoNextEligibilityInput {
            frame: self.candidate_input(),
            runtime_ms: self.runtime_ms,
            library_id: self.facts.library_id.clone(),
            post_credits_claimed: Some(post_credits_claimed),
        }
    }

    pub fn auto_next_config(&self) -> AutoNextConfig {
        let next = &self.settings.next;
        AutoNextConfig {
            has_next_episode: self.facts.has_next_episode,
            next_countdown: next.next_countdown,
            next_auto_play: next.next_auto_play,
            next_countdown_ms: Some(next.next_countdown_ms),
        }
    }
}
