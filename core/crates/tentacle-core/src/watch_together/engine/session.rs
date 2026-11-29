//! La SÉANCE d'un lecteur monté — l'horloge (rafale d'échantillons à
//! l'entrée, puis la cadence de séance), la déclaration au groupe (lancement
//! du média, présence, « je charge ») et le nettoyage à la sortie. Pendant des
//! deux premiers effets de `engine/useGroupSyncEngine.ts` (api-client).

use super::super::constants::{
    TICKS_PER_SECOND, WT_CLOCK_BURST_COUNT, WT_CLOCK_BURST_SPACING_MS, WT_CLOCK_SAMPLE_MS, WT_PROTOCOL_VERSION,
};
use super::super::js_num::{js_max, js_round};
use super::super::messages::WtClientMessage;
use super::SyncEngine;
use super::port::{EngineOutput, Step, send};
use super::timers::TimerKind;

impl SyncEngine {
    /// Entrée en séance : rafale d'échantillons d'horloge, puis la cadence de
    /// séance — deux horloges dérivent.
    pub(super) fn start_session(&mut self, step: &mut Step<'_>) {
        let timer = self
            .timers
            .set_interval(step.env.now, WT_CLOCK_BURST_SPACING_MS, TimerKind::ClockBurst);
        self.burst = Some((timer, 0));
        step.out.push(EngineOutput::SetClockSampling(Some(WT_CLOCK_SAMPLE_MS)));
    }

    pub(super) fn clock_burst_tick(&mut self, step: &mut Step<'_>) {
        let Some((timer, sent)) = self.burst else { return };
        step.out.push(EngineOutput::SampleClock);
        if sent + 1 >= WT_CLOCK_BURST_COUNT {
            self.timers.clear(timer);
            self.burst = None;
        } else {
            self.burst = Some((timer, sent + 1));
        }
    }

    /// Sortie de séance. Ne JAMAIS laisser un rattrapage doux actif : hors
    /// groupe, personne ne remettrait la vitesse à 1.
    pub(super) fn stop_session(&mut self, step: &mut Step<'_>) {
        if let Some((timer, _)) = self.burst.take() {
            self.timers.clear(timer);
        }
        step.out.push(EngineOutput::SetClockSampling(None));
        if self.shared.current_rate != 1.0 {
            self.shared.current_rate = 1.0;
            if let Some(player) = step.player.as_deref_mut() {
                player.set_rate(1.0);
            }
        }
        self.shared.cancel_scheduled_play(&mut self.timers);
        self.shared.pending_intent = None;
        let leaving = WtClientMessage::Presence {
            in_playback: false,
            item_id: None,
            protocol_version: None,
            rtt_ms: None,
        };
        send(&step.env, step.out, leaving);
        self.shared.last_buffering_sent = None;
        self.shared.soft_correction_since = None;
    }

    /// La déclaration au groupe, une fois par titre : lancement du média s'il
    /// n'est pas celui de la salle, présence, puis « je charge ».
    pub(super) fn declare(&mut self, step: &mut Step<'_>) {
        let env = step.env;
        let Some(item_id) = self.item_id.clone().filter(|_| self.active() && !self.declared) else {
            return;
        };
        let room_item = self.shared.room.as_ref().map(|room| room.item_id.clone());
        let needs_claim = room_item
            .as_ref()
            .is_some_and(|room_item| room_item.as_deref() != Some(item_id.as_str()));
        // Lancement d'un média : attendre de connaître la position de reprise du lanceur.
        if needs_claim && self.claim_start_seconds.is_none() {
            return;
        }
        self.declared = true;
        if needs_claim {
            // Arriver sur un lecteur avec un autre média = le lancer pour le
            // groupe (premier arrivé gagne, le serveur dédoublonne).
            let start = js_max(
                0.0,
                js_round(self.claim_start_seconds.unwrap_or(0.0) * TICKS_PER_SECOND),
            );
            let launch = WtClientMessage::SetItem {
                item_id: item_id.clone(),
                from_item_id: room_item.flatten(),
                reason: "manual".to_owned(),
                start_position_ticks: Some(start),
            };
            send(&env, step.out, launch);
        }
        let presence = WtClientMessage::Presence {
            in_playback: true,
            item_id: Some(item_id),
            protocol_version: Some(WT_PROTOCOL_VERSION),
            rtt_ms: env.clock_rtt_ms,
        };
        send(&env, step.out, presence);
        // Départ gelé : le groupe m'attend le temps que mon lecteur charge. Un
        // lecteur DÉJÀ prêt ne déclare pas un chargement que rien ne résoudrait.
        let already_ready = step
            .player
            .as_deref_mut()
            .is_some_and(|player| player.is_media_ready() == Some(true));
        let loading = WtClientMessage::Buffering {
            buffering: !already_ready,
            rtt_ms: env.clock_rtt_ms,
            position_ticks: None,
            barrier_id: None,
        };
        send(&env, step.out, loading);
        self.shared.last_buffering_sent = Some(!already_ready);
    }
}
