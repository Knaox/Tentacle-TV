//! WATCH TOGETHER — le PORT du lecteur (`WtPlayerPort`, `groupSyncDriver.ts`, `useGroupSyncEngine.ts`).
//! Le moteur de synchronisation vit dans le cœur (`watch_together/drive/`) ; ici on l'installe pour
//! cette lecture (`engineMount`, précision « coarse » : mpv), on lui dit la séance et le titre
//! (`engineRender`), on lui rapporte le lecteur — monté, sa position DATÉE (`video/mpv/clock.rs`)
//! deux fois par seconde en lecture, « je charge » / « prêt » et lecture ↔ pause (`signals.rs`),
//! sauts, échec, suite refusée — et on exécute ses ordres (`playerCommand`). Le canal de séance est
//! tenu par le cœur (serveur Tentacle, ou SyncPlay en direct) : rien à relayer. Rien ne se décide ici.
//! Éprouvé à deux apps de banc le 24/11 (`vague4f/wt/rapport.md`).

use std::time::{Duration, Instant};

use gpui::{Context, Subscription, Task};
use tentacle_client::{
    Event, PlaybackOverlayGesture, WatchTogetherAnswer, WatchTogetherEvent, WatchTogetherIntent, WtEngineProps,
    WtPlayerCommand, WtPlayerSnapshot, WtPrecision, WtRemoteDismissal, WtSeatView, WtSessionView,
};
use tentacle_gpui_kit::engine;

use super::PlayerStage;
use crate::contract::SeekMode;

mod bench;
mod gestures;
mod signals;

/// Le lecteur est regardé à ce rythme (les délais de `signals.rs` échoient sans fait nouveau), un
/// instantané de routine deux fois par seconde tant qu'il joue (un toutes les 30 s triplait l'écart).
const PLAYER_WATCH: Duration = Duration::from_millis(50);
const ROUTINE_SNAPSHOT: Duration = Duration::from_millis(500);
/// Un changement de pause vu moins longtemps que ça après un ordre du moteur en est l'écho.
const COMMAND_ECHO: Duration = Duration::from_millis(1_500);

#[derive(Default)]
pub(super) struct WtPort {
    /// Le moteur est installé dans le cœur pour cette lecture.
    mounted: bool,
    /// La séance de l'appareil (évènement `session` du cœur).
    view: Option<WtSessionView>,
    /// Ce que le moteur dit de cette lecture : séance active, titre du groupe (`None` : rien dit).
    pub(super) seat: Option<WtSeatView>,
    /// Ce qui a été signalé au moteur (« je charge », « prêt », pause) et ce qui reste à dire.
    signals: signals::Signals,
    last_snapshot: Option<Instant>,
    /// Un saut ORDONNÉ par le moteur est en vol : son atterrissage n'est pas un geste.
    commanded_seek: bool,
    /// La dernière pause ou lecture ORDONNÉE par le moteur : le lecteur qui s'y range n'est pas un geste.
    commanded_pause: Option<(bool, Instant)>,
    /// Le dernier rendu envoyé : un rendu identique ne repart pas.
    last_props: Option<WtEngineProps>,
    events: Option<Subscription>,
    _watch: Option<Task<()>>,
}

impl PlayerStage {
    /// Ce lecteur joue le titre du groupe.
    pub(super) fn on_group_item(&self) -> bool {
        self.wt.seat.is_some_and(|seat| seat.on_group_item)
    }

    /// Ce que dit le lecteur, relevé maintenant : sa position DATÉE (l'heure de sa mesure sur le fil
    /// de mpv, pas celle de l'envoi) — le cœur la prolonge jusqu'à l'instant de son pas.
    fn wt_snapshot(&self, cx: &Context<Self>) -> Option<WtPlayerSnapshot> {
        let player = self.playing.as_ref()?.player.read(cx);
        let state = player.state();
        let dated = player.dated_position().filter(|sample| sample.position.is_finite());
        let (position_seconds, at_ms) = match dated {
            Some(sample) => (sample.position, sample.at_ms),
            // Rien de mesuré encore (le flux s'ouvre) : la position dite à l'ouverture, datée à la réception.
            None => (state.position_seconds.filter(|position| position.is_finite())?, 0.0),
        };
        Some(WtPlayerSnapshot {
            position_seconds,
            paused: state.paused,
            media_ready: Some(state.started),
            seeking: Some(state.seeking),
            buffering: Some(state.buffering),
            rate: Some(state.rate),
            at_ms,
        })
    }

    fn wt_ask(&self, intent: WatchTogetherIntent, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |_, _| {
            let kind = serde_json::to_value(&intent)
                .ok()
                .and_then(|value| value.get("type").and_then(|kind| kind.as_str().map(str::to_owned)));
            // Un refus du moteur se voit dans la trace du lecteur (sinon un port inerte ne laisse rien).
            if let Err(refused) = client.ask(intent).await {
                crate::video::mpv::trace::line(
                    "wt",
                    || serde_json::json!({ "refused": kind, "why": format!("{refused:?}") }),
                );
            }
        })
        .detach();
    }

    /// Une lecture s'ouvre : le moteur s'installe pour elle, la séance se lit, le lecteur est regardé.
    pub(super) fn mount_wt(&mut self, cx: &mut Context<Self>) {
        if !engine::is_installed(cx) {
            return;
        }
        if self.wt.events.is_none() {
            self.wt.events = Some(engine::on_event(cx, |stage: &mut Self, event, cx| {
                if let Event::WatchTogether(event) = event {
                    stage.on_wt_event(event, cx);
                }
            }));
        }
        self.wt.signals = signals::Signals::default();
        self.wt.commanded_seek = false;
        self.wt.commanded_pause = None;
        self.wt.last_props = None;
        if !self.wt.mounted {
            self.wt.mounted = true;
            let mount = WatchTogetherIntent::EngineMount {
                device: String::new(),
                precision: WtPrecision::Coarse,
            };
            self.wt_ask(mount, cx);
            self.wt_ask(WatchTogetherIntent::PlayerMounted { mounted: true }, cx);
            self.wt_ask(WatchTogetherIntent::SessionView, cx);
        }
        self.render_wt(cx);
        self.wt._watch = Some(cx.spawn(async move |stage, cx| {
            loop {
                cx.background_executor().timer(PLAYER_WATCH).await;
                if stage.update(cx, |stage, cx| stage.wt_routine(cx)).is_err() {
                    return;
                }
            }
        }));
    }

    /// La lecture se ferme : le moteur se retire (il quitte la lecture de la séance).
    pub(super) fn unmount_wt(&mut self, cx: &mut Context<Self>) {
        self.wt._watch = None;
        if std::mem::take(&mut self.wt.mounted) {
            self.wt_ask(WatchTogetherIntent::PlayerMounted { mounted: false }, cx);
            self.wt_ask(WatchTogetherIntent::EngineUnmount, cx);
        }
        self.wt.seat = None;
    }

    /// La séance ou le titre a peut-être changé : ce que le moteur en dit.
    pub(super) fn render_wt(&mut self, cx: &mut Context<Self>) {
        if !self.wt.mounted {
            return;
        }
        let Some(playing) = &self.playing else { return };
        let session = playing.session.read(cx);
        let claim = session
            .watch
            .as_ref()
            .and_then(|watch| watch.as_ref().ok())
            .map(|watch| watch.resume_seconds.unwrap_or(0.0));
        let view = self.wt.view.as_ref();
        let props = WtEngineProps {
            room: view.and_then(|view| view.room.clone()),
            is_in_group: view.is_some_and(|view| view.is_in_group),
            self_id: view.and_then(|view| view.self_id.clone()),
            item_id: Some(playing.target.item_id.clone()),
            claim_start_seconds: claim,
        };
        if self.wt.last_props.as_ref() == Some(&props) {
            return;
        }
        self.wt.last_props = Some(props.clone());
        let client = engine::client(cx);
        cx.spawn(async move |stage, cx| {
            let intent = WatchTogetherIntent::EngineRender { props: Box::new(props) };
            if let Ok(WatchTogetherAnswer::EngineRender(seat)) = client.ask(intent).await {
                crate::video::mpv::trace::line("wt", || serde_json::json!({ "seat": format!("{seat:?}") }));
                let _ = stage.update(cx, |stage, cx| {
                    stage.wt.seat = Some(seat);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn on_wt_event(&mut self, event: &WatchTogetherEvent, cx: &mut Context<Self>) {
        if !self.wt.mounted {
            return;
        }
        crate::video::mpv::trace::line("wt", || {
            let kind = serde_json::to_value(event)
                .ok()
                .and_then(|value| value.get("type").cloned());
            serde_json::json!({ "event": kind })
        });
        match event {
            WatchTogetherEvent::Session { view, .. } => {
                gestures::trace_room(view);
                self.wt.view = Some((**view).clone());
                self.render_wt(cx);
            }
            WatchTogetherEvent::PlayerCommand { command } => self.run_wt_command(*command, cx),
            WatchTogetherEvent::RemoteDismiss { dismissal } => {
                let gesture = match dismissal {
                    WtRemoteDismissal::Segment { segment_type } => PlaybackOverlayGesture::RemoteSegmentDismiss {
                        segment_type: *segment_type,
                    },
                    WtRemoteDismissal::Next => PlaybackOverlayGesture::RemoteNextDismiss,
                };
                self.overlay_wt_gesture(gesture, cx);
            }
            _ => {}
        }
    }

    fn overlay_wt_gesture(&mut self, gesture: PlaybackOverlayGesture, cx: &mut Context<Self>) {
        if let Some(playing) = &self.playing {
            playing
                .overlay
                .update(cx, |overlay, cx| overlay.step(Some(gesture), cx));
        }
    }

    /// Un ordre du moteur, exécuté sur le lecteur dès réception (`executeCommand`).
    fn run_wt_command(&mut self, command: WtPlayerCommand, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        crate::video::mpv::trace::line("wt", || serde_json::json!({ "command": format!("{command:?}") }));
        match command {
            WtPlayerCommand::Play => {
                self.wt.commanded_pause = Some((false, Instant::now()));
                playing.player.update(cx, |player, _| player.play());
            }
            WtPlayerCommand::Pause => {
                self.wt.commanded_pause = Some((true, Instant::now()));
                playing.player.update(cx, |player, _| player.pause());
            }
            WtPlayerCommand::SeekTo { seconds } => {
                self.wt.commanded_seek = true;
                playing
                    .player
                    .update(cx, |player, _| player.seek(seconds, SeekMode::Exact));
            }
            WtPlayerCommand::SetRate { rate } => playing.player.update(cx, |player, _| player.set_rate(rate)),
            WtPlayerCommand::CancelAutoNext => self.overlay_wt_gesture(PlaybackOverlayGesture::RemoteNextDismiss, cx),
            // Le geste qui lève les restrictions de lecture automatique (WebKit) : rien pour mpv.
            WtPlayerCommand::PrimeGesture => {}
        }
    }

    /// Le battement du port : ce qui reste à signaler (les délais échoient sans fait nouveau), puis
    /// la routine d'instantanés tant que le lecteur joue.
    fn wt_routine(&mut self, cx: &mut Context<Self>) {
        if !self.wt.mounted {
            return;
        }
        self.watch_wt(cx);
        self.wt_bench_knob(cx);
        let playing = self
            .playing
            .as_ref()
            .is_some_and(|playing| playing.player.read(cx).state().is_playing());
        if !playing || self.wt.last_snapshot.is_some_and(|at| at.elapsed() < ROUTINE_SNAPSHOT) {
            return;
        }
        if let Some(snapshot) = self.wt_snapshot(cx) {
            self.wt.last_snapshot = Some(Instant::now());
            self.wt_ask(WatchTogetherIntent::PlayerSnapshot { snapshot }, cx);
        }
    }
}
