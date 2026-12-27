//! Le MOTEUR DE SYNCHRONISATION d'un lecteur monté — pendant de
//! `engine/useGroupSyncEngine.ts` et de ses parties (api-client) : la séance
//! (horloge, déclaration au groupe, nettoyage), l'application des états
//! distants (`remote_apply`), les intents locaux (`intents`), la correction
//! de dérive (`drift_loop`), le placement et la reconnexion (`upkeep`).
//!
//! C'est une MACHINE À ÉTATS : elle ne lit aucune horloge et ne parle à aucun
//! réseau. Chaque entrée est un PAS (`Step`) : l'instant, le lecteur, et ce
//! qui en sort (messages de séance, demandes d'échantillons d'horloge). Ses
//! minuteries sont des échéances (`next_due`, `advance`). Elle ne sait rien de
//! son transport : les états qu'elle reçoit et les messages qu'elle émet ont
//! la forme du canal Tentacle ; SyncPlay les traduit (`transport`).
//!
//! Le cycle de vie reprend celui des effets React d'origine — mêmes
//! dépendances, même ordre : nettoyages d'abord, corps ensuite.

mod drift_loop;
mod gestures;
mod intents;
mod port;
mod remote_apply;
#[cfg(test)]
mod replay;
mod session;
mod shared;
mod timers;
mod upkeep;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::constants::WT_DRIFT_LOOP_MS;
use super::messages::WtServerMessage;
use super::model::WtRoomState;
use super::position::PlaybackAnchor;
use super::session_rules::{is_barrier_participant, is_group_session_active};

pub use port::{EngineOutput, Env, PlayerPort, Precision, Step};

use intents::SeekDebounce;
use remote_apply::BarrierPoll;
use shared::Shared;
use timers::{TimerKind, Timers};
use upkeep::PlacementPoll;

/// Ce que le moteur reçoit à chaque « rendu » : la séance de l'appareil et le
/// titre que son lecteur joue.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtEngineProps")]
pub struct EngineProps {
    pub room: Option<WtRoomState>,
    pub is_in_group: bool,
    pub self_id: Option<String>,
    pub item_id: Option<String>,
    /// Position initiale à revendiquer si CE lecteur lance le média pour le
    /// groupe ; rien tant qu'elle n'est pas connue (le lancement est différé).
    pub claim_start_seconds: Option<f64>,
}

/// Les dépendances des effets au dernier rendu.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
struct Deps {
    active: bool,
    enabled: bool,
    item_id: Option<String>,
    claim_start_seconds: Option<f64>,
    epoch: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct SyncEngine {
    shared: Shared,
    timers: Timers,
    is_in_group: bool,
    item_id: Option<String>,
    claim_start_seconds: Option<f64>,
    /// Rien : pas (ou plus) monté.
    deps: Option<Deps>,
    /// Rafale d'horloge de l'entrée en séance : son échéance, ses envois.
    burst: Option<(u64, u32)>,
    /// La déclaration au groupe (présence + chargement) est faite pour ce titre.
    declared: bool,
    /// Dernier état de lecture appliqué — détection des seeks distants.
    applied_snapshot: Option<PlaybackAnchor>,
    barrier_poll: Option<BarrierPoll>,
    drift_timer: Option<u64>,
    /// Position lue au battement précédent pendant un chargement déclaré.
    loading_pos: Option<f64>,
    tick_timer: Option<u64>,
    seek_debounce: Option<SeekDebounce>,
    /// Lectures demandées au serveur, en attente de réponse : (échéance, epoch).
    watchdogs: Vec<(u64, f64)>,
    placement_poll: Option<PlacementPoll>,
    placement_attempts: u32,
    /// Le canal était-il ouvert au dernier changement d'état vu ?
    was_open: bool,
}

impl SyncEngine {
    /// `device` : l'appareil des jetons de seek — un tirage par chargement de
    /// l'app, minuscules et chiffres (16 au plus).
    pub fn new(device: impl Into<String>) -> Self {
        Self {
            shared: Shared::new(device.into()),
            timers: Timers::default(),
            is_in_group: false,
            item_id: None,
            claim_start_seconds: None,
            deps: None,
            burst: None,
            declared: false,
            applied_snapshot: None,
            barrier_poll: None,
            drift_timer: None,
            loading_pos: None,
            tick_timer: None,
            seek_debounce: None,
            watchdogs: Vec::new(),
            placement_poll: None,
            placement_attempts: 0,
            was_open: false,
        }
    }

    /// Une séance est active sur le titre de ce lecteur.
    pub fn active(&self) -> bool {
        is_group_session_active(self.is_in_group, self.shared.room.as_ref(), self.item_id.as_deref())
    }

    /// … et ce titre est celui de la salle : la synchronisation tourne.
    pub fn on_group_item(&self) -> bool {
        self.active()
            && self
                .shared
                .room
                .as_ref()
                .is_some_and(|room| room.item_id == self.item_id)
    }

    /// La salle attend que CE lecteur soit posé sur une cible.
    pub fn barrier_waits_for_me(&self) -> bool {
        self.on_group_item() && is_barrier_participant(self.shared.room.as_ref(), self.shared.self_id.as_deref())
    }

    /// La prochaine échéance du moteur (heure de l'appareil), s'il y en a une.
    pub fn next_due(&self) -> Option<f64> {
        self.timers.next_due()
    }

    /// Un « rendu » : la séance ou le titre a peut-être changé. Les effets dont
    /// les dépendances ont bougé sont nettoyés, puis rejoués, dans l'ordre.
    pub fn render(&mut self, props: EngineProps, step: &mut Step<'_>) {
        let prev = self.deps.take();
        if prev.is_none() {
            self.was_open = step.env.socket_open;
        }
        self.shared.room = props.room;
        self.shared.self_id = props.self_id;
        self.is_in_group = props.is_in_group;
        self.item_id = props.item_id;
        self.claim_start_seconds = props.claim_start_seconds;
        let next = Deps {
            active: self.active(),
            enabled: self.on_group_item(),
            item_id: self.item_id.clone(),
            claim_start_seconds: self.claim_start_seconds,
            epoch: self.shared.room.as_ref().map(|room| room.epoch),
        };
        let changed = |same: fn(&Deps, &Deps) -> bool| prev.as_ref().is_none_or(|prev| !same(prev, &next));
        let session = changed(|a, b| a.active == b.active && a.item_id == b.item_id);
        let item = changed(|a, b| a.item_id == b.item_id);
        let declaration = session || changed(|a, b| a.claim_start_seconds == b.claim_start_seconds);
        let enabled = changed(|a, b| a.enabled == b.enabled);
        let apply = enabled || changed(|a, b| a.epoch == b.epoch);
        let drift = enabled || item;

        if let Some(prev) = &prev {
            self.cleanup(prev, [session, enabled, drift, item], step);
        }
        self.deps = Some(next.clone());

        if session && next.active {
            self.start_session(step);
        }
        if item {
            self.declared = false;
        }
        if declaration {
            self.declare(step);
        }
        if apply {
            self.apply_room_state(step);
        }
        if drift && next.enabled {
            self.loading_pos = None;
            self.drift_timer = Some(
                self.timers
                    .set_interval(step.env.now, WT_DRIFT_LOOP_MS, TimerKind::DriftLoop),
            );
        }
        if enabled && next.enabled {
            self.start_beacon(step.env.now);
        }
        if item {
            self.placement_attempts = 0;
        }
        // S'abonner à l'état du canal le dit tout de suite.
        if session && next.active {
            self.reconnect_listener(step.env.socket_open, step);
        }
    }

    /// Le lecteur se démonte : tout est nettoyé, plus rien n'est programmé.
    pub fn unmount(&mut self, step: &mut Step<'_>) {
        if let Some(prev) = self.deps.take() {
            self.cleanup(&prev, [true; 4], step);
        }
    }

    /// Les nettoyages des effets, dans leur ordre : séance, application des
    /// états, boucle de dérive, balise, placement.
    fn cleanup(&mut self, prev: &Deps, [session, enabled, drift, item]: [bool; 4], step: &mut Step<'_>) {
        if session && prev.active {
            self.stop_session(step);
        }
        if enabled && prev.enabled {
            self.shared.cancel_scheduled_play(&mut self.timers);
            self.stop_barrier_poll();
            self.applied_snapshot = None;
            self.shared.confirmed_barrier = None;
        }
        if drift && let Some(timer) = self.drift_timer.take() {
            self.timers.clear(timer);
        }
        if enabled && let Some(timer) = self.tick_timer.take() {
            self.timers.clear(timer);
        }
        if item {
            self.stop_placement();
        }
    }

    /// Un message du canal (tous types) : les évènements hors état, l'écho des intents.
    pub fn on_socket_message(&mut self, message: &WtServerMessage, step: &mut Step<'_>) {
        if self.deps.as_ref().is_some_and(|deps| deps.enabled) {
            self.on_engine_socket_message(message, step);
        }
    }

    /// Le canal s'ouvre ou se ferme.
    pub fn on_socket_status(&mut self, open: bool, step: &mut Step<'_>) {
        if self.deps.as_ref().is_some_and(|deps| deps.active) {
            self.reconnect_listener(open, step);
        }
    }

    /// Fait sonner les échéances arrivées à `step.env.now`, dans l'ordre.
    /// Pour l'exactitude, l'hôte réveille le moteur À sa prochaine échéance.
    pub fn advance(&mut self, step: &mut Step<'_>) {
        while self.advance_one(step) {}
    }

    /// Fait sonner UNE échéance arrivée (la plus ancienne) ; faux s'il n'y en a pas.
    pub fn advance_one(&mut self, step: &mut Step<'_>) -> bool {
        let Some((timer, kind)) = self.timers.pop_due(step.env.now) else {
            return false;
        };
        {
            match kind {
                TimerKind::ClockBurst => self.clock_burst_tick(step),
                TimerKind::DriftLoop => self.drift_tick(step),
                TimerKind::Tick => self.beacon_tick(step),
                TimerKind::BarrierPoll => self.barrier_poll_tick(step),
                TimerKind::PlacementPoll => self.placement_poll_tick(step),
                TimerKind::ScheduledPlay => self.scheduled_play_fire(timer, step),
                TimerKind::SeekDebounce => self.seek_debounce_fire(step),
                TimerKind::RequestPlayWatchdog => self.request_play_watchdog_fire(timer, step),
            }
        }
        true
    }
}
