//! Le SIÈGE : le moteur d'un appareil, son lecteur vu à travers la porte, son
//! horloge, et le réveil qui le fait avancer à ses échéances.
//!
//! Chaque opération est UN pas du moteur : l'instant est lu une fois, le
//! moteur travaille sur l'état emprunté, puis — l'emprunt rendu — ce qui en
//! sort part vers le client (un écouteur peut rappeler la porte : jamais sous
//! l'emprunt), et le prochain réveil est pris.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::super::WatchTogetherEvent;
use super::super::clock_sync::ClockSync;
use super::super::engine::{EngineOutput, Env, PlayerPort, Precision, Step};
use super::super::engine::{EngineProps, SyncEngine};
use super::super::journal;
use super::super::messages::WtServerMessage;
use super::super::{direct, server};
use super::snapshot::{PlayerCommand, PlayerSnapshot, SnapshotPlayer};
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::TaskHandle;

struct Seat {
    engine: SyncEngine,
    player: SnapshotPlayer,
    /// Le lecteur du client est monté : le moteur peut lui parler.
    player_mounted: bool,
    channel_open: bool,
    clock: ClockSync,
    /// Le dernier rendu demandé par le client : rejoué quand la séance en direct change.
    props: EngineProps,
}

/// L'état que le domaine garde d'une intention à la suivante.
#[derive(Default)]
pub struct WtDrive {
    seat: Option<Seat>,
    wake: Option<TaskHandle>,
    /// Le rang du réveil en cours : un réveil d'avant qui sonne encore se tait.
    generation: u64,
}

/// Ce que le moteur dit de lui après un rendu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtSeatView")]
pub struct SeatView {
    /// La séance est active pour ce lecteur.
    pub active: bool,
    /// Ce lecteur joue le titre du groupe.
    pub on_group_item: bool,
}

/// Ce qui sort d'un pas : les ordres au lecteur vont au client ; ce que le moteur dit au groupe va au
/// canal — celui du cœur en direct (SyncPlay), sinon la socket que le client tient encore.
fn emit(context: &CoreContext, outputs: Vec<EngineOutput>, commands: Vec<PlayerCommand>) {
    let say = |event: WatchTogetherEvent| context.events.emit(&Event::WatchTogether(event));
    for command in commands {
        say(WatchTogetherEvent::PlayerCommand { command });
    }
    let direct = direct::state::is_running(context);
    // La séance avec serveur tenue par le cœur (web et bureau Dioxus) : le cœur écrit lui-même au canal.
    let server = !direct && server::runtime::is_running(context);
    for output in outputs {
        match output {
            EngineOutput::Send(message) if direct => direct::outbox::send(context, &message),
            EngineOutput::Send(message) if server => {
                if let Ok(message) = serde_json::to_value(&message) {
                    server::runtime::send(context, &message);
                }
            }
            EngineOutput::SampleClock if server => server::runtime::sample_clock(context),
            EngineOutput::SetClockSampling(period_ms) if server => {
                server::runtime::set_clock_sampling(context, period_ms)
            }
            EngineOutput::Send(message) => {
                if let Ok(message) = serde_json::to_value(&message) {
                    say(WatchTogetherEvent::ChannelSend { message });
                }
            }
            EngineOutput::SampleClock if direct => direct::outbox::sample_clock(context),
            // En direct, le canal relève l'heure du serveur à son propre rythme.
            EngineOutput::SetClockSampling(_) if direct => {}
            EngineOutput::SampleClock => say(WatchTogetherEvent::ClockSampleNow),
            EngineOutput::SetClockSampling(period_ms) => say(WatchTogetherEvent::ClockSampling { period_ms }),
        }
    }
}

/// Prend le prochain réveil : à l'échéance la plus proche du moteur.
fn schedule(context: &CoreContext) {
    let now = context.now_ms() as f64;
    let (due, generation) = context.with_state(|drive: &mut WtDrive| {
        if let Some(wake) = drive.wake.take() {
            wake.cancel();
        }
        drive.generation += 1;
        (
            drive.seat.as_ref().and_then(|seat| seat.engine.next_due()),
            drive.generation,
        )
    });
    let Some(due) = due else { return };
    let delay = (due - now).max(0.0).ceil() as u64;
    let waker = context.clone();
    let handle = context.timers.after(delay, move || wake(&waker, generation));
    context.with_state(|drive: &mut WtDrive| {
        if drive.generation == generation {
            drive.wake = Some(handle);
        }
    });
}

fn wake(context: &CoreContext, generation: u64) {
    if context.read_state(|drive: &WtDrive| drive.generation) == generation {
        step(context, None, |engine, step| engine.advance(step));
    }
}

/// UN pas du moteur. `snapshot` : ce que le client dit de son lecteur à cet
/// instant, posé avant le pas. Rien si aucun siège n'est installé.
fn step<R>(
    context: &CoreContext,
    snapshot: Option<&PlayerSnapshot>,
    work: impl FnOnce(&mut SyncEngine, &mut Step<'_>) -> R,
) -> Option<R> {
    let now = context.now_ms() as f64;
    let perf_now = context.host.clock.monotonic_ms() as f64;
    // En direct, le canal et l'horloge sont ceux du cœur (lus AVANT d'emprunter le siège).
    let link = direct::state::link(context, now);
    let held_open = server::runtime::channel_open(context);
    let (result, outputs, commands) = context.with_state(|drive: &mut WtDrive| {
        let seat = drive.seat.as_mut()?;
        if let Some(snapshot) = snapshot {
            seat.player.apply(snapshot);
        }
        seat.player.begin(now);
        let env = Env {
            now,
            perf_now,
            socket_open: link.map_or(held_open.unwrap_or(seat.channel_open), |link| link.socket_open),
            clock_offset_ms: link.map_or_else(|| seat.clock.offset_ms(now), |link| link.clock_offset_ms),
            clock_rtt_ms: link.map_or_else(|| seat.clock.rtt_ms(now), |link| link.clock_rtt_ms),
        };
        let mut out = Vec::new();
        let player: Option<&mut dyn PlayerPort> = if seat.player_mounted {
            Some(&mut seat.player)
        } else {
            None
        };
        let mut step = Step {
            env,
            player,
            out: &mut out,
        };
        let result = work(&mut seat.engine, &mut step);
        Some((result, out, seat.player.take_commands()))
    })?;
    emit(context, outputs, commands);
    schedule(context);
    Some(result)
}

/// Installe le moteur de cet appareil (et retire celui d'avant, proprement).
pub fn mount(context: &CoreContext, device: String, precision: Precision) {
    unmount(context);
    context.with_state(|drive: &mut WtDrive| {
        drive.seat = Some(Seat {
            engine: SyncEngine::new(device),
            player: SnapshotPlayer::new(precision),
            player_mounted: false,
            channel_open: false,
            clock: ClockSync::default(),
            props: EngineProps::default(),
        });
    });
}

/// Retire le moteur : ses effets sont nettoyés (il quitte la séance du lecteur), son réveil annulé.
pub fn unmount(context: &CoreContext) {
    step(context, None, |engine, step| engine.unmount(step));
    context.with_state(|drive: &mut WtDrive| {
        drive.seat = None;
        drive.generation += 1;
        if let Some(wake) = drive.wake.take() {
            wake.cancel();
        }
    });
}

pub fn render(context: &CoreContext, props: EngineProps) -> Option<SeatView> {
    context.with_state(|drive: &mut WtDrive| {
        if let Some(seat) = drive.seat.as_mut() {
            seat.props = props;
        }
    });
    rerender(context)
}

/// Rejoue le dernier rendu du client — avec la séance que le cœur tient (direct, ou canal du serveur).
pub fn rerender(context: &CoreContext) -> Option<SeatView> {
    let props = context.read_state(|drive: &WtDrive| drive.seat.as_ref().map(|seat| seat.props.clone()))?;
    let props = server::runtime::effective_props(context, direct::state::effective_props(context, props));
    let view = step(context, None, |engine, step| {
        engine.render(props, step);
        SeatView {
            active: engine.active(),
            on_group_item: engine.on_group_item(),
        }
    });
    journal::seat(context, view);
    view
}

/// Un état de salle venu du canal en direct : l'écho des demandes du moteur d'abord, la séance ensuite.
pub fn room_message(context: &CoreContext, message: &WtServerMessage) {
    step(context, None, |engine, step| engine.on_socket_message(message, step));
    rerender(context);
}

/// Le lecteur du client est monté (ou démonté) ; rien si aucun siège.
pub fn player_mounted(context: &CoreContext, mounted: bool) -> Option<()> {
    context.with_state(|drive: &mut WtDrive| drive.seat.as_mut().map(|seat| seat.player_mounted = mounted))
}

pub fn player_snapshot(context: &CoreContext, snapshot: &PlayerSnapshot) -> Option<()> {
    context.with_state(|drive: &mut WtDrive| {
        drive.seat.as_mut().map(|seat| {
            seat.player.apply(snapshot);
        })
    })
}

pub fn play_state(context: &CoreContext, paused: bool, echo: bool, snapshot: Option<&PlayerSnapshot>) -> Option<()> {
    step(context, snapshot, |engine, step| {
        engine.notify_play_state(paused, echo, step)
    })
}

pub fn seeked(context: &CoreContext, seconds: f64, explicit: bool, snapshot: Option<&PlayerSnapshot>) -> Option<()> {
    step(context, snapshot, |engine, step| {
        engine.notify_seek(seconds, explicit, step)
    })
}

pub fn buffering(
    context: &CoreContext,
    buffering: bool,
    freeze_at_seconds: Option<f64>,
    snapshot: Option<&PlayerSnapshot>,
) -> Option<()> {
    step(context, snapshot, |engine, step| {
        engine.notify_buffering(buffering, freeze_at_seconds, step)
    })
}

pub fn fatal_error(context: &CoreContext) -> Option<()> {
    step(context, None, |engine, step| engine.notify_fatal_error(step))
}

pub fn auto_next_dismiss(context: &CoreContext) -> Option<()> {
    step(context, None, |engine, step| engine.notify_auto_next_dismiss(step))
}

pub fn skip_intro_dismiss(context: &CoreContext, segment_type: &str) -> Option<()> {
    step(context, None, |engine, step| {
        engine.notify_skip_intro_dismiss(segment_type, step)
    })
}

/// Lecture demandée par l'utilisateur : vrai, le moteur s'en charge (ne joue pas toi-même).
pub fn request_play(context: &CoreContext, snapshot: Option<&PlayerSnapshot>) -> Option<bool> {
    step(context, snapshot, |engine, step| engine.request_play(step))
}

/// Un message du canal de séance, tel que le client l'a reçu.
pub fn channel_message(context: &CoreContext, raw: &Value) -> Option<()> {
    let message = WtServerMessage::parse(raw);
    step(context, None, |engine, step| engine.on_socket_message(&message, step))
}

pub fn channel_status(context: &CoreContext, open: bool) -> Option<()> {
    context.with_state(|drive: &mut WtDrive| drive.seat.as_mut().map(|seat| seat.channel_open = open))?;
    step(context, None, |engine, step| engine.on_socket_status(open, step))
}

/// Le décalage d'horloge du siège (serveur − appareil, ms) ; rien sans siège ni échantillon.
pub fn clock_offset_ms(context: &CoreContext, now: f64) -> Option<f64> {
    context.read_state(|drive: &WtDrive| drive.seat.as_ref().and_then(|seat| seat.clock.offset_ms(now)))
}

/// Un échantillon d'horloge : parti à `sent_at`, le serveur disait `server_time`, revenu à `received_at`.
pub fn clock_sample(context: &CoreContext, sent_at: f64, server_time: f64, received_at: f64) -> Option<()> {
    context.with_state(|drive: &mut WtDrive| {
        drive
            .seat
            .as_mut()
            .map(|seat| seat.clock.record(sent_at, server_time, received_at))
    })
}
