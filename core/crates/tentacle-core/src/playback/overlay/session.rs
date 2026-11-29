//! UNE lecture vue par la coquille : son état d'un pas à l'autre, et le pas.
//!
//! Portage à l'identique de ce que `usePlaybackOverlay` (api-client) tenait
//! dans ses états React et ses cinq crochets — `useMutedSegments`,
//! `usePostCreditsClaim`, `useAutoNextDispatch`, `useGroupSkipProposal`,
//! `useEndOfPlaybackExit`. Deux leçons héritées tiennent toujours : le saut se
//! JOUE hors de la règle (un effet rendu au lecteur, jamais pendant un rendu),
//! et la croix agit sur l'habillage que le lecteur a vu — le dernier rendu.

use crate::playback::segments::{
    AutoNextEffect, AutoNextInput, AutoNextState, INTRO_SKIP_IDLE, IntroSkipAction, IntroSkipInput, IntroSkipState,
    PlayerOverlay, SegmentAction, SegmentType, SkipAction, SkipCandidate, SkipLabelKey, auto_next_eligible,
    auto_next_idle, countdown_allowed, decide_auto_next, decide_intro_skip, find_skip_candidate, has_rewound_past_skip,
    js_max, segments_to_release,
};

use super::facts::PlaybackOverlayFacts;
use super::frame::Frame;
use super::view::{PlaybackOverlayEffect, PlaybackOverlayView};

/// La cadence des pas pendant un décompte, et au repos.
pub const OVERLAY_FRAME_COUNTING_MS: f64 = 250.0;
pub const OVERLAY_FRAME_IDLE_MS: f64 = 1_000.0;

pub(super) struct OverlaySession {
    /// Le titre des derniers faits (`undefined` compris) : son changement réarme tout.
    pub seen_item: Option<String>,
    pub skip: IntroSkipState,
    pub previous_visible: bool,
    /// La position visée par le dernier saut — repasser derrière elle réarme.
    pub skip_target_ms: Option<f64>,
    /// Les passages en sourdine, dans l'ordre du refus, et la position du refus.
    pub muted: Vec<(SegmentType, f64)>,
    /// Le début du générique dont la scène post-générique est revendiquée.
    pub post_credits_from: Option<f64>,
    pub next: AutoNextState,
    /// La dernière proposition de saut faite à la salle (une par entrée dans le passage).
    pub proposed: Option<String>,
    /// Le titre pour lequel la sortie de fin de lecture est déjà partie.
    pub exited_for: Option<String>,
    /// L'heure (ms) du dernier pas d'horloge : le temps écoulé se compte d'ici.
    pub last_tick_at: Option<f64>,
    /// Le dernier habillage rendu : celui que la croix vise.
    pub shown: PlayerOverlay,
}

impl Default for OverlaySession {
    fn default() -> Self {
        Self {
            seen_item: None,
            skip: INTRO_SKIP_IDLE,
            previous_visible: false,
            skip_target_ms: None,
            muted: Vec::new(),
            post_credits_from: None,
            next: auto_next_idle(),
            proposed: None,
            exited_for: None,
            last_tick_at: None,
            shown: PlayerOverlay::None,
        }
    }
}

impl OverlaySession {
    /// Un pas : les faits, puis le geste s'il y en a un — sinon le temps qui a passé.
    pub fn step(
        &mut self,
        now: f64,
        facts: &PlaybackOverlayFacts,
        gesture: Option<super::facts::PlaybackOverlayGesture>,
    ) -> PlaybackOverlayView {
        let frame = Frame::new(facts);
        let mut effects = Vec::new();
        self.follow_item(&frame, &mut effects);
        match gesture {
            Some(gesture) => self.gesture(gesture, &frame, &mut effects),
            None => {
                let elapsed = self.last_tick_at.map_or(0.0, |at| js_max(0.0, now - at));
                self.last_tick_at = Some(now);
                self.tick(elapsed, &frame, &mut effects);
            }
        }
        self.exit_if_done(&frame, &mut effects);
        self.view(&frame, effects)
    }

    /// Changement d'épisode : tout se réarme — sourdines, scène revendiquée,
    /// enchaînement, saut. Un titre absent (ou vide) ne réarme rien.
    fn follow_item(&mut self, frame: &Frame<'_>, effects: &mut Vec<PlaybackOverlayEffect>) {
        let item = frame.facts.item_id.clone();
        if self.seen_item == item {
            return;
        }
        self.seen_item.clone_from(&item);
        let Some(item_id) = item.filter(|id| !id.is_empty()) else {
            return;
        };
        self.muted.clear();
        self.post_credits_from = None;
        self.dispatch_next(AutoNextInput::Item { item_id }, frame, effects);
        self.skip = INTRO_SKIP_IDLE;
        self.previous_visible = false;
        self.skip_target_ms = None;
    }

    /// Un battement : fait avancer les deux réducteurs, joue le saut à échéance.
    fn tick(&mut self, elapsed_ms: f64, frame: &Frame<'_>, effects: &mut Vec<PlaybackOverlayEffect>) {
        let facts = frame.facts;
        let now_ms = frame.position_ms;
        let candidate = find_skip_candidate(&frame.candidate_input());
        let visible = candidate.is_some() && !frame.scrubbing();
        // Un passage mis en sourdine ne compte plus : la croix a aussi coupé ça.
        let silenced = candidate
            .as_ref()
            .is_some_and(|candidate| self.is_muted(candidate.segment.segment_type));
        let active = visible
            && !silenced
            && candidate
                .as_ref()
                .is_some_and(|candidate| candidate.settings.action == SegmentAction::Auto)
            && countdown_allowed(facts.group_session);
        let proposable = candidate.as_ref().filter(|_| visible && !silenced);
        self.propose_group_skip(proposable, frame, effects);

        // Les trois refus que le RETOUR EN ARRIÈRE lève : la scène revendiquée,
        // les passages refusés (jamais en séance), le saut attendu.
        // `positionMs >= from` faux, `NaN` compris (une position inconnue lève aussi).
        if self
            .post_credits_from
            .is_some_and(|from| now_ms < from || now_ms.is_nan() || from.is_nan())
        {
            self.post_credits_from = None;
        }
        if !self.muted.is_empty() {
            let stale = segments_to_release(&self.muted, now_ms, frame.group_session());
            self.muted.retain(|(kind, _)| !stale.contains(kind));
        }
        if has_rewound_past_skip(now_ms, self.skip_target_ms) {
            self.skip_target_ms = None;
            if matches!(self.skip, IntroSkipState::Skipped { .. }) {
                self.skip = INTRO_SKIP_IDLE;
            }
        }

        let input = IntroSkipInput::Frame {
            visible,
            active,
            elapsed_ms,
            delay_ms: candidate.as_ref().map(|candidate| candidate.settings.auto_delay_ms),
        };
        let (state, action) = decide_intro_skip(self.skip, input, self.previous_visible);
        self.previous_visible = visible;
        self.skip = state;
        if action == IntroSkipAction::Skip
            && let Some(candidate) = &candidate
        {
            self.run_action(candidate, effects);
        }

        // LE MÊME sélecteur que l'arbitre, candidat de saut compris.
        let eligible = !frame.scrubbing()
            && facts.has_started
            && auto_next_eligible(&frame.eligibility(self.post_credits_from.is_some()));
        let input = AutoNextInput::Frame {
            eligible,
            ended: facts.playback_ended,
            elapsed_ms,
            // Ce qu'il reste de média : le décompte expire AVANT la fin.
            remaining_media_ms: Some(js_max(0.0, frame.runtime_ms - now_ms)),
        };
        self.dispatch_next(input, frame, effects);
    }

    pub(super) fn is_muted(&self, kind: SegmentType) -> bool {
        self.muted.iter().any(|(muted, _)| *muted == kind)
    }

    /// Refuser un passage, en retenant d'où (la position d'un refus déjà là est mise à jour).
    pub(super) fn mute(&mut self, kind: SegmentType, position_ms: f64) {
        match self.muted.iter_mut().find(|(muted, _)| *muted == kind) {
            Some(entry) => entry.1 = position_ms,
            None => self.muted.push((kind, position_ms)),
        }
    }

    /// Le saut d'un candidat : rejoindre la scène post-générique, c'est demander à la VOIR.
    pub(super) fn run_action(&mut self, candidate: &SkipCandidate, effects: &mut Vec<PlaybackOverlayEffect>) {
        if candidate.label_key == SkipLabelKey::SkipToPostCredits {
            self.post_credits_from = Some(candidate.segment.start_ms);
        }
        effects.push(match candidate.action {
            SkipAction::Seek { to_ms } => PlaybackOverlayEffect::Seek { to_ms },
            SkipAction::NextEpisode => PlaybackOverlayEffect::NextEpisode,
            SkipAction::EndOfPlayback => PlaybackOverlayEffect::EndOfPlayback,
        });
    }

    pub(super) fn dispatch_next(
        &mut self,
        input: AutoNextInput,
        frame: &Frame<'_>,
        effects: &mut Vec<PlaybackOverlayEffect>,
    ) {
        let (state, effect) = decide_auto_next(&self.next, &input, &frame.auto_next_config());
        self.next = state;
        if effect == AutoNextEffect::NextEpisode {
            effects.push(PlaybackOverlayEffect::NextEpisode);
        }
    }

    /// En séance, le saut d'un passage se PROPOSE à la salle — une fois par
    /// entrée dans le passage ; c'est le serveur qui arme le décompte.
    fn propose_group_skip(
        &mut self,
        candidate: Option<&SkipCandidate>,
        frame: &Frame<'_>,
        effects: &mut Vec<PlaybackOverlayEffect>,
    ) {
        let Some(candidate) = candidate else {
            self.proposed = None;
            return;
        };
        let facts = frame.facts;
        if !frame.group_session() || !facts.proposes_skip || frame.scrubbing() {
            return;
        }
        let SkipAction::Seek { to_ms } = candidate.action else {
            return;
        };
        let kind = candidate.segment.segment_type;
        if candidate.settings.action != SegmentAction::Auto || self.is_muted(kind) {
            return;
        }
        let key = format!(
            "{}:{kind:?}:{}",
            facts.item_id.as_deref().unwrap_or(""),
            candidate.segment.start_ms
        );
        if self.proposed.as_deref() == Some(key.as_str()) {
            return;
        }
        self.proposed = Some(key);
        effects.push(PlaybackOverlayEffect::SkipPropose {
            segment_type: kind,
            is_episode: facts.is_episode,
            segment_start_ms: candidate.segment.start_ms,
            to_ms,
        });
    }

    /// LA sortie de fin de lecture, une fois par titre : à l'EOF, si l'affiche
    /// de fin n'est pas due et qu'aucun épisode n'est en route.
    fn exit_if_done(&mut self, frame: &Frame<'_>, effects: &mut Vec<PlaybackOverlayEffect>) {
        let facts = frame.facts;
        if !facts.playback_ended || !facts.has_started || self.next.chained {
            return;
        }
        if facts.has_next_episode && frame.settings.next.next_final_card && !self.next.final_dismissed {
            return;
        }
        if self.exited_for == facts.item_id {
            return;
        }
        self.exited_for.clone_from(&facts.item_id);
        effects.push(PlaybackOverlayEffect::EndOfPlayback);
    }
}
