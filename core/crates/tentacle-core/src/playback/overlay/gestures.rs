//! Les gestes sur l'habillage, et ce que la coquille MONTRE après un pas.
//!
//! Chaque surface porte SON refus : la croix d'un bouton de saut met le TYPE
//! de passage en sourdine pour toute la lecture ; celle de la carte ou de la
//! pilule refuse la suite ; celle de l'affiche de fin, l'affiche seulement. En
//! séance, refuser la carte annule aussi le décompte de l'épisode — sinon le
//! refuseur ré-armerait seul à l'EOF et embarquerait la salle qu'il refusait.

use std::collections::BTreeMap;

use crate::playback::segments::{
    AutoNextInput, IntroSkipInput, IntroSkipState, OverlayArbiterInput, OverlayCountdowns, OverlayDismissals,
    PlayerOverlay, SKIP_DELAY_DEFAULT_MS, SkipAction, arbitrate_overlay, decide_intro_skip, displayed_countdown,
    displayed_next_countdown, find_skip_candidate, is_segment_silenced,
};

use super::facts::PlaybackOverlayGesture;
use super::frame::Frame;
use super::session::{OVERLAY_FRAME_COUNTING_MS, OVERLAY_FRAME_IDLE_MS, OverlaySession};
use super::view::{PlaybackOverlayEffect, PlaybackOverlayMuted, PlaybackOverlayTotals, PlaybackOverlayView};

impl OverlaySession {
    pub(super) fn gesture(
        &mut self,
        gesture: PlaybackOverlayGesture,
        frame: &Frame<'_>,
        effects: &mut Vec<PlaybackOverlayEffect>,
    ) {
        let position_ms = frame.position_ms;
        match gesture {
            PlaybackOverlayGesture::Dismiss => match self.shown {
                PlayerOverlay::Skip { segment_type, .. } => {
                    self.skip = decide_intro_skip(self.skip, IntroSkipInput::Dismiss, true).0;
                    self.mute(segment_type, position_ms);
                    effects.push(PlaybackOverlayEffect::SegmentDismissNotify { segment_type });
                }
                PlayerOverlay::NextCard { is_final, .. } => self.dismiss_next(is_final, frame, effects),
                PlayerOverlay::NextButton { .. } => self.dismiss_next(false, frame, effects),
                PlayerOverlay::None => {}
            },
            PlaybackOverlayGesture::SkipNow => {
                let Some(candidate) = find_skip_candidate(&frame.candidate_input()) else {
                    return;
                };
                self.skip = decide_intro_skip(self.skip, IntroSkipInput::SkipNow, true).0;
                self.skip_target_ms = match candidate.action {
                    SkipAction::Seek { to_ms } => Some(to_ms),
                    _ => None,
                };
                self.run_action(&candidate, effects);
            }
            PlaybackOverlayGesture::PlayNow => self.dispatch_next(AutoNextInput::PlayNow, frame, effects),
            PlaybackOverlayGesture::CancelNextCountdown => {
                self.dispatch_next(AutoNextInput::CancelCountdown, frame, effects);
            }
            PlaybackOverlayGesture::RemoteSegmentDismiss { segment_type } => {
                // Le refus d'un membre vaut pour la salle et toute la lecture —
                // même pour un passage que NOTRE position n'a pas atteint.
                self.mute(segment_type, position_ms);
                let current = find_skip_candidate(&frame.candidate_input());
                if current.is_some_and(|candidate| candidate.segment.segment_type == segment_type) {
                    self.skip = decide_intro_skip(self.skip, IntroSkipInput::Dismiss, true).0;
                }
            }
            PlaybackOverlayGesture::RemoteNextDismiss => {
                // Sa croix masque NOTRE carte et annule le décompte de l'épisode ;
                // l'affiche de fin reste une PROPOSITION chez nous.
                self.dispatch_next(AutoNextInput::Dismiss, frame, effects);
                self.dispatch_next(AutoNextInput::CancelCountdown, frame, effects);
            }
        }
    }

    fn dismiss_next(&mut self, is_final: bool, frame: &Frame<'_>, effects: &mut Vec<PlaybackOverlayEffect>) {
        let input = if is_final {
            AutoNextInput::DismissFinal
        } else {
            AutoNextInput::Dismiss
        };
        self.dispatch_next(input, frame, effects);
        if !is_final && frame.group_session() {
            self.dispatch_next(AutoNextInput::CancelCountdown, frame, effects);
        }
        effects.push(PlaybackOverlayEffect::NextDismissNotify);
    }

    /// Ce qui se montre : UN habillage, décidé par l'arbitre commun.
    pub(super) fn view(&mut self, frame: &Frame<'_>, effects: Vec<PlaybackOverlayEffect>) -> PlaybackOverlayView {
        let facts = frame.facts;
        let candidate = find_skip_candidate(&frame.candidate_input());
        let overlay = if frame.scrubbing() {
            PlayerOverlay::None
        } else {
            let muted: Vec<_> = self.muted.iter().map(|(kind, _)| *kind).collect();
            // Trois raisons de taire la pilule, une seule d'insister : le saut
            // demandé, le refus du passage en cours, et la SOURDINE — qui ne
            // cède que le temps où les contrôles sont à l'écran.
            let segments = candidate.as_ref().map_or_else(BTreeMap::new, |candidate| {
                let kind = candidate.segment.segment_type;
                let refused = matches!(self.skip, IntroSkipState::Dismissed | IntroSkipState::Skipped { .. });
                let silenced = is_segment_silenced(muted.as_slice(), kind, facts.controls_visible)
                    || (!muted.contains(&kind) && refused);
                BTreeMap::from([(kind, silenced)])
            });
            let group_countdown = facts.group_skip.filter(|group| {
                candidate
                    .as_ref()
                    .is_some_and(|candidate| candidate.segment.segment_type == group.segment_type)
            });
            arbitrate_overlay(&OverlayArbiterInput {
                eligibility: frame.eligibility(self.post_credits_from.is_some()),
                playback_ended: facts.playback_ended,
                controls_visible: facts.controls_visible,
                muted_segments: Some(muted),
                dismissed: OverlayDismissals {
                    segments,
                    // `chained` musèle aussi l'affiche : la navigation est en vol.
                    next_card: self.next.dismissed || self.next.chained,
                    final_card: self.next.final_dismissed || self.next.chained,
                },
                countdowns: OverlayCountdowns {
                    skip: group_countdown
                        .map_or_else(|| displayed_countdown(self.skip), |group| Some(group.countdown_seconds)),
                    next: displayed_next_countdown(&self.next),
                },
            })
        };
        self.shown = overlay;
        let counting = matches!(self.skip, IntroSkipState::Countdown { .. })
            || self.next.remaining_ms.is_some()
            || facts.group_skip.is_some();
        PlaybackOverlayView {
            overlay,
            countdown_totals: PlaybackOverlayTotals {
                skip_ms: candidate.map_or(SKIP_DELAY_DEFAULT_MS, |candidate| candidate.settings.auto_delay_ms),
                // La durée dont le minuteur est PARTI : le moteur la raccourcit près de la fin.
                next_ms: self.next.armed_ms.unwrap_or(frame.settings.next.next_countdown_ms),
            },
            muted_segments: self
                .muted
                .iter()
                .map(|(segment_type, at_ms)| PlaybackOverlayMuted {
                    segment_type: *segment_type,
                    at_ms: *at_ms,
                })
                .collect(),
            effects,
            frame_in_ms: if counting {
                OVERLAY_FRAME_COUNTING_MS
            } else {
                OVERLAY_FRAME_IDLE_MS
            },
        }
    }
}
