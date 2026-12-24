//! La PANNE DE JELLYFIN vue par le lecteur (`useJellyfinOutage`, `useOutageGate`, `outageGate.ts`) :
//! le serveur Tentacle dit l'état de Jellyfin (`server:jellyfin`, rendu par le moteur en
//! `LibraryEvent::JellyfinHealth`) ; pendant la panne aucune erreur n'est dite (le lecteur joue sa
//! réserve), un message temporaire le dit (`outage_notice.rs`), et au RETOUR le flux est rouvert à
//! la même position s'il le faut (perdu pendant la panne, fini avant la fin, image restée
//! arrêtée). Toutes les règles sont au moteur (`library::health::outage`, `playback::recovery` :
//! la vue, le portillon, le message, la perte du flux de mpv) ; ici, leur fil.
//! Le menu de débogage peut SIMULER une panne (`simulate_outage`) : jamais sur le serveur de Damien.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{Context, Subscription, Task};
use tentacle_client::{Event, LibraryAnswer, LibraryEvent, LibraryIntent, LiveSessionAnswer, LiveSessionIntent};
use tentacle_core::library::health::outage::{
    JellyfinHealth, JellyfinHealthState, OutagePhase, OutageView, receive_jellyfin_health,
};
use tentacle_core::playback::recovery::{
    MpvStreamLostInput, OutageGate, OutageGateAction, OutageGateOutcome, PlaybackJellyfinHealthState, PlaybackOrigin,
    PlaybackOutagePhase, mpv_stream_lost, outage_gate_log_line, outage_gate_state_for, outage_reaches, outage_view_for,
};
use tentacle_gpui_kit::engine;

use super::PlayerStage;
use super::outage_notice::OutageNoticeState;
use crate::contract::{PlayerError, PlayerErrorCode};

/// L'heure du moteur (millisecondes depuis l'époque Unix).
pub(super) fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_secs_f64() * 1000.0)
}

pub(super) fn playback_state(state: JellyfinHealthState) -> PlaybackJellyfinHealthState {
    match state {
        JellyfinHealthState::Up => PlaybackJellyfinHealthState::Up,
        JellyfinHealthState::Restarting => PlaybackJellyfinHealthState::Restarting,
        JellyfinHealthState::ShuttingDown => PlaybackJellyfinHealthState::ShuttingDown,
        JellyfinHealthState::Down => PlaybackJellyfinHealthState::Down,
        JellyfinHealthState::Starting => PlaybackJellyfinHealthState::Starting,
    }
}

pub(super) fn playback_phase(phase: OutagePhase) -> PlaybackOutagePhase {
    match phase {
        OutagePhase::None => PlaybackOutagePhase::None,
        OutagePhase::Outage => PlaybackOutagePhase::Outage,
        OutagePhase::Long => PlaybackOutagePhase::Long,
        OutagePhase::Recovering => PlaybackOutagePhase::Recovering,
    }
}

#[derive(Default)]
pub(super) struct OutageState {
    pub(super) health: JellyfinHealth,
    pub(super) view: Option<OutageView>,
    gate: OutageGate,
    /// Une erreur du lecteur tue pendant la panne : l'écran d'échec ne paraît pas.
    pub(super) silenced: bool,
    pub(super) notice: OutageNoticeState,
    /// L'écoute des évènements du moteur (posée à la première lecture : le moteur est là).
    events: Option<Subscription>,
    /// La vue change d'elle-même (panne longue, fin de la reprise) ; le portillon a une minuterie.
    _next_change: Option<Task<()>>,
    _wake: Option<Task<()>>,
    /// Où un flux coupé a déjà été rouvert (`reopen_if_cut`).
    cut_at: Option<f64>,
    /// Le lecteur attendait-il des données au pas d'avant ?
    was_stalled: bool,
    /// L'origine pour laquelle la vue a été calculée (un fichier de l'appareil se sait un instant
    /// APRÈS l'ouverture : `follow_origin`).
    seen_origin: Option<PlaybackOrigin>,
}

impl PlayerStage {
    /// À l'ouverture d'une lecture : l'écoute des annonces de Jellyfin (une fois), un portillon neuf.
    pub(super) fn arm_outage(&mut self, cx: &mut Context<Self>) {
        if self.outage.events.is_none() && engine::is_installed(cx) {
            self.outage.events = Some(engine::on_event(cx, |stage: &mut Self, event, cx| {
                if let Event::Library(LibraryEvent::JellyfinHealth { health }) = event {
                    stage.on_health(*health, cx);
                }
            }));
            // La veille du moteur (sans effet si elle tourne déjà) : en DIRECT, c'est elle qui mène la
            // santé de Jellyfin (socket du compte et sondes) — sans elle, aucun bandeau, et un
            // redémarrage de Jellyfin fermait la lecture (H-9). Avec serveur : son canal.
            let client = engine::client(cx);
            cx.spawn(async move |stage, cx| {
                let start = LibraryIntent::LiveSession(LiveSessionIntent::LiveStart {});
                if let Ok(LibraryAnswer::LiveSession(LiveSessionAnswer::LiveStart(status))) = client.ask(start).await {
                    let _ = stage.update(cx, |stage, cx| {
                        if status.health != stage.outage.health {
                            stage.on_health(status.health, cx);
                        }
                    });
                }
            })
            .detach();
        }
        self.outage.gate = OutageGate::new();
        self.outage.silenced = false;
        self.outage.was_stalled = false;
        self.outage.cut_at = None;
        self.refresh_outage(cx);
    }

    /// D'où vient ce qui se joue : un fichier GARDÉ sur l'appareil ne dépend pas de Jellyfin — la panne
    /// ne s'y dit pas, n'y tait rien, n'y rouvre rien (la règle du moteur, `outage_scope` : K-1).
    pub(super) fn origin(&self, cx: &Context<Self>) -> PlaybackOrigin {
        let local = self
            .playing
            .as_ref()
            .is_some_and(|playing| playing.session.read(cx).local.is_some());
        PlaybackOrigin::of(local)
    }

    /// La séance a changé : si elle se révèle un fichier de l'appareil (le moteur le dit un instant
    /// après l'ouverture), la vue de la panne se recalcule — un bandeau déjà posé s'en va.
    fn follow_origin(&mut self, cx: &mut Context<Self>) {
        if self.outage.seen_origin.is_some_and(|seen| seen != self.origin(cx)) {
            self.outage.silenced = false;
            self.refresh_outage(cx);
        }
    }

    /// L'état de Jellyfin que le portillon de CETTE lecture lit (`outage_gate_state_for`).
    fn gate_state(&self, cx: &Context<Self>) -> PlaybackJellyfinHealthState {
        outage_gate_state_for(self.origin(cx), playback_state(self.outage.health.state))
    }

    /// Menu de débogage : Jellyfin passe à `state` (« depuis » maintenant), comme une annonce du serveur.
    pub(crate) fn simulate_outage(&mut self, state: JellyfinHealthState, cx: &mut Context<Self>) {
        let now = now_ms();
        if let Some(health) = receive_jellyfin_health(&self.outage.health, state, now, now) {
            self.on_health(health, cx);
        }
    }

    fn on_health(&mut self, health: JellyfinHealth, cx: &mut Context<Self>) {
        let returned = health.recoveries > self.outage.health.recoveries;
        self.outage.health = health;
        let state = self.gate_state(cx);
        // Le retour de Jellyfin ne rouvre jamais un fichier de l'appareil (K-1).
        if returned && outage_reaches(self.origin(cx)) {
            let started = self.playing.as_ref().is_some_and(|p| p.player.read(cx).state().started);
            let outcome = self.outage.gate.recovered(now_ms(), state, started, true);
            self.on_gate(outcome, cx);
        }
        self.refresh_outage(cx);
    }

    /// La vue de la panne à l'instant, le message, et le prochain changement de la vue.
    pub(super) fn refresh_outage(&mut self, cx: &mut Context<Self>) {
        let origin = self.origin(cx);
        self.outage.seen_origin = Some(origin);
        let view = outage_view_for(origin, &self.outage.health, now_ms(), None);
        self.outage.view = Some(view);
        if !view.suppress_errors && self.outage.health.state == JellyfinHealthState::Up {
            self.outage.silenced = false;
        }
        self.update_outage_notice(view, cx);
        self.outage._next_change = view.next_change_in_ms.map(|ms| {
            cx.spawn(async move |stage, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(ms.max(0.0) as u64 + 50))
                    .await;
                let _ = stage.update(cx, |stage, cx| stage.refresh_outage(cx));
            })
        });
        cx.notify();
    }

    /// Un échec signalé (`problem/`) passe par le portillon : tu pendant la panne (la lecture joue sa
    /// réserve), sinon diagnostiqué (`Diagnose`).
    pub(super) fn report_to_gate(&mut self, cx: &mut Context<Self>) {
        let state = self.gate_state(cx);
        let outcome = self.outage.gate.report(now_ms(), state);
        if outcome.action == OutageGateAction::Silenced {
            self.outage.silenced = true;
        }
        self.on_gate(outcome, cx);
    }

    /// Après chaque pas du lecteur : une attente nouvelle passe par le portillon.
    pub(super) fn watch_outage(&mut self, cx: &mut Context<Self>) {
        // Le fichier de l'appareil se sait un instant après l'ouverture : la vue suit (K-1).
        self.follow_origin(cx);
        let Some(playing) = &self.playing else { return };
        let player = playing.player.read(cx).state();
        let stalled = player.buffering && player.started;
        if stalled != self.outage.was_stalled {
            let state = self.gate_state(cx);
            let outcome = self.outage.gate.stalled(stalled, now_ms(), state);
            self.on_gate(outcome, cx);
        }
        self.outage.was_stalled = stalled;
    }

    /// Ce que le portillon a décidé : rouvrir, interroger le moteur, ou se réveiller plus tard.
    fn on_gate(&mut self, outcome: OutageGateOutcome, cx: &mut Context<Self>) {
        if let Some(line) = outage_gate_log_line(&outcome.action) {
            log_line(&line);
        }
        let state = self.gate_state(cx);
        match outcome.action {
            OutageGateAction::Reopen { .. } => self.reopen_after_outage(cx),
            OutageGateAction::Diagnose => self.diagnose_pending(cx),
            OutageGateAction::CheckStream { check } => {
                let lost = self.mpv_stream_lost(cx);
                let next = self.outage.gate.stream_checked(check, lost, now_ms(), state);
                return self.on_gate(next, cx);
            }
            _ => {}
        }
        self.outage._wake = outcome.wake_at.map(|at| {
            cx.spawn(async move |stage, cx| {
                let wait = (at - now_ms()).max(0.0);
                cx.background_executor().timer(Duration::from_millis(wait as u64)).await;
                let _ = stage.update(cx, |stage, cx| {
                    let state = stage.gate_state(cx);
                    let outcome = stage.outage.gate.wake(now_ms(), state);
                    stage.on_gate(outcome, cx);
                });
            })
        });
    }

    /// `desktopStreamLost` : un transcodage est toujours rouvert ; une lecture directe l'est si le
    /// cache de mpv a fini AVANT la fin du titre.
    fn mpv_stream_lost(&self, cx: &Context<Self>) -> bool {
        let Some(playing) = &self.playing else { return false };
        let transcoding = playing
            .session
            .read(cx)
            .stream
            .as_ref()
            .is_some_and(|stream| !stream.is_direct_play);
        let player = playing.player.read(cx);
        let cache = player
            .mpv_property("demuxer-cache-state")
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok());
        mpv_stream_lost(&MpvStreamLostInput {
            transcoding,
            cache_eof: cache.as_ref().and_then(|c| c.get("eof")).and_then(|v| v.as_bool()),
            cache_end_s: cache.as_ref().and_then(|c| c.get("cache-end")).and_then(|v| v.as_f64()),
            duration_s: player.state().duration_seconds,
        })
    }

    /// Le flux s'est arrêté loin de la fin (`video/ending.rs`) alors que le serveur répond : la connexion seule s'est
    /// perdue. Il se rouvre au même endroit, une fois par endroit — un fichier vraiment tronqué finit par le dire.
    pub(super) fn reopen_if_cut(&mut self, error: PlayerError, cx: &mut Context<Self>) -> bool {
        let cut = error.code == PlayerErrorCode::Network && error.engine_code.is_none();
        if !cut || self.gate_state(cx) != PlaybackJellyfinHealthState::Up {
            return false;
        }
        let Some(playing) = &self.playing else { return false };
        let at = playing.player.read(cx).state().position_seconds.unwrap_or(0.0);
        if self.outage.cut_at.is_some_and(|last| (at - last).abs() < 10.0) {
            return false;
        }
        self.outage.cut_at = Some(at);
        self.reopen_after_outage(cx);
        true
    }

    /// Le flux rouvert à la même position (mêmes pistes, nouvelle session).
    pub(super) fn reopen_after_outage(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let at = playing.player.read(cx).state().position_seconds.unwrap_or(0.0);
        self.outage.silenced = false;
        playing.session.update(cx, |session, cx| session.reopen(at, cx));
        self.clear_problem();
    }
}

fn log_line(line: &str) {
    eprintln!("{line}");
    crate::video::mpv::trace::line("outage", || serde_json::json!({ "log": line }));
}
