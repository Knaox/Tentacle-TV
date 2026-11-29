//! Le PORTILLON DE PANNE tenu par le cœur — ce que `useOutageGate` et
//! `useOutageNotice` (api-client) tenaient dans un lecteur React : l'état du
//! portillon d'UN lecteur d'un appel à l'autre, sa minuterie (l'image arrêtée
//! après le retour de Jellyfin), et l'occasion du message déjà dite.
//!
//! Un lecteur OUVRE son portillon à son montage et le FERME à son démontage :
//! deux lecteurs qui se croisent (un épisode en enchaîne un autre) ont chacun
//! le leur. La règle est celle de `outage_gate.rs`, inchangée ; ici, seulement
//! sa place dans le cœur et sa minuterie.
//!
//! ⚠️ L'état de santé de Jellyfin n'est PAS tenu par le cœur (la porte de la
//! bibliothèque ne rend que des règles pures) : chaque geste le reçoit, lu à
//! l'instant comme `deps.state()`, et le cœur garde le dernier dit pour sa
//! minuterie — qui, comme dans le TypeScript, relit l'état quand elle tombe.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::outage_copy::PlaybackJellyfinHealthState;
use super::outage_gate::{OutageGate, OutageGateAction, OutageGateOutcome, OutageReturnCheck, outage_gate_log_line};
use super::outage_notice::{OutageNoticeModel, outage_notice_of};
use super::outage_view::PlaybackOutagePhase;
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::host::TaskHandle;
use crate::playback::PlaybackEvent;

/// Le portillon nommé n'est pas (ou plus) ouvert.
pub const REFUSAL_OUTAGE_GATE_UNKNOWN: &str = "outage_gate_unknown";

/// Ce qu'un geste sur le portillon a décidé.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackOutageGateStep {
    pub action: OutageGateAction,
    /// L'heure à laquelle le cœur réveillera ce portillon (image arrêtée
    /// après le retour) ; `null` : aucune minuterie n'est armée.
    pub wake_at: Option<f64>,
    /// La ligne à écrire dans la console du lecteur, s'il y en a une.
    pub log: Option<String>,
}

/// Le portillon d'un lecteur, sa minuterie, et l'occasion du message déjà dite.
struct GateSeat {
    id: u32,
    gate: OutageGate,
    timer: Option<TaskHandle>,
    done_occasion: Option<String>,
}

/// Les portillons ouverts : une case du cœur (`context.with_state`).
pub struct PlaybackOutageGates {
    /// Le dernier état de Jellyfin dit par un client.
    health: PlaybackJellyfinHealthState,
    next_id: u32,
    seats: Vec<GateSeat>,
}

impl Default for PlaybackOutageGates {
    fn default() -> Self {
        Self {
            health: PlaybackJellyfinHealthState::Up,
            next_id: 1,
            seats: Vec::new(),
        }
    }
}

impl PlaybackOutageGates {
    fn seat(&mut self, id: u32) -> Result<&mut GateSeat, Refusal> {
        self.seats
            .iter_mut()
            .find(|seat| seat.id == id)
            .ok_or(Refusal(REFUSAL_OUTAGE_GATE_UNKNOWN))
    }
}

fn now_of(context: &CoreContext) -> f64 {
    context.now_ms() as f64
}

/// Un lecteur se monte : son portillon, neuf. Rend son numéro.
pub fn open_outage_gate(context: &CoreContext) -> u32 {
    context.with_state(|gates: &mut PlaybackOutageGates| {
        let id = gates.next_id;
        gates.next_id = gates.next_id.wrapping_add(1).max(1);
        gates.seats.push(GateSeat {
            id,
            gate: OutageGate::new(),
            timer: None,
            done_occasion: None,
        });
        id
    })
}

/// Le lecteur se ferme (`dispose`) : plus de minuterie, plus de portillon.
/// Fermer un portillon déjà fermé ne refuse rien.
pub fn close_outage_gate(context: &CoreContext, id: u32) {
    let timer = context.with_state(|gates: &mut PlaybackOutageGates| {
        let index = gates.seats.iter().position(|seat| seat.id == id)?;
        let mut seat = gates.seats.remove(index);
        seat.gate.dispose();
        seat.timer
    });
    if let Some(timer) = timer {
        timer.cancel();
    }
}

/// L'état de Jellyfin a changé : la minuterie d'un portillon le lira en tombant.
pub fn outage_gate_health(context: &CoreContext, state: PlaybackJellyfinHealthState) {
    context.with_state(|gates: &mut PlaybackOutageGates| gates.health = state);
}

/// Un geste sur le portillon `id` : l'état de Jellyfin est noté, la règle
/// décide, et la minuterie du cœur suit l'échéance que la règle a armée.
fn gesture(
    context: &CoreContext,
    id: u32,
    state: PlaybackJellyfinHealthState,
    act: impl FnOnce(&mut OutageGate, f64) -> OutageGateOutcome,
) -> Result<PlaybackOutageGateStep, Refusal> {
    let now = now_of(context);
    let (outcome, previous) = context.with_state(|gates: &mut PlaybackOutageGates| {
        gates.health = state;
        let seat = gates.seat(id)?;
        Ok::<_, Refusal>((act(&mut seat.gate, now), seat.timer.take()))
    })?;
    if let Some(previous) = previous {
        previous.cancel();
    }
    arm(context, id, outcome.wake_at, now);
    Ok(PlaybackOutageGateStep {
        log: outage_gate_log_line(&outcome.action),
        action: outcome.action,
        wake_at: outcome.wake_at,
    })
}

/// Arme la minuterie du portillon jusqu'à `wake_at` (rien : aucune).
fn arm(context: &CoreContext, id: u32, wake_at: Option<f64>, now: f64) {
    let Some(wake_at) = wake_at else {
        return;
    };
    let waker = context.clone();
    // Des millisecondes entières, jamais négatives : la conversion est exacte.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let delay = (wake_at - now).max(0.0).ceil() as u64;
    let handle = context.timers.after(delay, move || wake(&waker, id));
    context.with_state(|gates: &mut PlaybackOutageGates| match gates.seat(id) {
        Ok(seat) => seat.timer = Some(handle),
        Err(_) => handle.cancel(),
    });
}

/// L'échéance est arrivée : l'image est-elle restée arrêtée après le retour ?
/// Si oui, le flux est à rouvrir — et le cœur le DIT (personne ne l'a demandé).
fn wake(context: &CoreContext, id: u32) {
    let now = now_of(context);
    let outcome = context.with_state(|gates: &mut PlaybackOutageGates| {
        let health = gates.health;
        let seat = gates.seat(id).ok()?;
        seat.timer = None;
        Some(seat.gate.wake(now, health))
    });
    let Some(outcome) = outcome else {
        return;
    };
    arm(context, id, outcome.wake_at, now);
    if let OutageGateAction::Reopen { reason } = outcome.action {
        context.events.emit(&Event::Playback(PlaybackEvent::OutageGateReopen {
            gate: id,
            reason,
            log: outage_gate_log_line(&outcome.action).unwrap_or_default(),
        }));
    }
}

/// Le lecteur rapporte une erreur : tue pendant la panne, rouverte après le
/// retour (une fois), sinon diagnostiquée.
pub fn outage_gate_report(
    context: &CoreContext,
    id: u32,
    state: PlaybackJellyfinHealthState,
) -> Result<PlaybackOutageGateStep, Refusal> {
    gesture(context, id, state, |gate, now| gate.report(now, state))
}

/// Jellyfin vient de revenir (`recoveries` a changé).
pub fn outage_gate_recovered(
    context: &CoreContext,
    id: u32,
    state: PlaybackJellyfinHealthState,
    started: bool,
    engine_checks_stream: bool,
) -> Result<PlaybackOutageGateStep, Refusal> {
    gesture(context, id, state, |gate, now| {
        gate.recovered(now, state, started, engine_checks_stream)
    })
}

/// La réponse du moteur au bon rendu par le retour (`CheckStream`).
pub fn outage_gate_stream_checked(
    context: &CoreContext,
    id: u32,
    state: PlaybackJellyfinHealthState,
    check: OutageReturnCheck,
    lost: bool,
) -> Result<PlaybackOutageGateStep, Refusal> {
    gesture(context, id, state, |gate, now| {
        gate.stream_checked(check, lost, now, state)
    })
}

/// Le lecteur attend des données (`true`) ou rejoue (`false`).
pub fn outage_gate_stalled(
    context: &CoreContext,
    id: u32,
    state: PlaybackJellyfinHealthState,
    on: bool,
) -> Result<PlaybackOutageGateStep, Refusal> {
    gesture(context, id, state, |gate, now| gate.stalled(on, now, state))
}

/// Le message de la panne pour ce lecteur ; rien pour l'occasion déjà dite.
pub fn outage_gate_notice(
    context: &CoreContext,
    id: u32,
    phase: PlaybackOutagePhase,
    state: PlaybackJellyfinHealthState,
    recoveries: f64,
) -> Result<Option<OutageNoticeModel>, Refusal> {
    context.with_state(|gates: &mut PlaybackOutageGates| {
        let seat = gates.seat(id)?;
        Ok(outage_notice_of(
            phase,
            state,
            recoveries,
            seat.done_occasion.as_deref(),
        ))
    })
}

/// Le compte à rebours du message est fini, ou il a été chassé : il ne
/// reparaît qu'à la prochaine occasion. `occasion` nulle : rien n'est dit.
pub fn outage_gate_notice_done(context: &CoreContext, id: u32, occasion: Option<String>) -> Result<(), Refusal> {
    context.with_state(|gates: &mut PlaybackOutageGates| {
        gates.seat(id)?.done_occasion = occasion;
        Ok(())
    })
}
