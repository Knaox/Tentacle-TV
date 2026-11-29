//! Ce que la porte rend du siège (`watchTogether.*`).

use super::super::{WatchTogetherAnswer as A, WatchTogetherIntent as I};
use super::seat;
use super::snapshot::PlayerSnapshot;
use crate::context::CoreContext;
use crate::door::Refusal;

/// Aucun moteur n'est installé : `engineMount` d'abord.
const NO_ENGINE: Refusal = Refusal("wt_no_engine");

/// Un instantané sans heure (`atMs` ≤ 0 : un client en processus, sans horloge à lui) est daté à sa
/// réception — la traversée y est nulle.
fn stamped(context: &CoreContext, snapshot: PlayerSnapshot) -> PlayerSnapshot {
    if snapshot.at_ms > 0.0 {
        return snapshot;
    }
    PlayerSnapshot {
        at_ms: context.now_ms() as f64,
        ..snapshot
    }
}

fn stamp(context: &CoreContext, snapshot: Option<PlayerSnapshot>) -> Option<PlayerSnapshot> {
    snapshot.map(|snapshot| stamped(context, snapshot))
}

pub fn handle(context: &CoreContext, intent: I) -> Result<A, Refusal> {
    Ok(match intent {
        I::EngineMount { device, precision } => {
            // Sans appareil donné (un client en processus, sans tirage à lui) : le cœur le tire.
            let device = if device.is_empty() {
                context.random.uuid_v4().replace('-', "").chars().take(8).collect()
            } else {
                device
            };
            seat::mount(context, device, precision);
            A::EngineMount
        }
        I::EngineUnmount => {
            seat::unmount(context);
            A::EngineUnmount
        }
        I::EngineRender { props } => A::EngineRender(seat::render(context, *props).ok_or(NO_ENGINE)?),
        I::PlayerMounted { mounted } => {
            seat::player_mounted(context, mounted).ok_or(NO_ENGINE)?;
            A::PlayerMounted
        }
        I::PlayerSnapshot { snapshot } => {
            seat::player_snapshot(context, &stamped(context, snapshot)).ok_or(NO_ENGINE)?;
            A::PlayerSnapshot
        }
        I::PlayerPlayState { paused, echo, snapshot } => {
            seat::play_state(context, paused, echo, stamp(context, snapshot).as_ref()).ok_or(NO_ENGINE)?;
            A::PlayerPlayState
        }
        I::PlayerSeeked {
            seconds,
            explicit,
            snapshot,
        } => {
            seat::seeked(context, seconds, explicit, stamp(context, snapshot).as_ref()).ok_or(NO_ENGINE)?;
            A::PlayerSeeked
        }
        I::PlayerBuffering {
            buffering,
            freeze_at_seconds,
            snapshot,
        } => {
            seat::buffering(context, buffering, freeze_at_seconds, stamp(context, snapshot).as_ref())
                .ok_or(NO_ENGINE)?;
            A::PlayerBuffering
        }
        I::PlayerFatalError => {
            seat::fatal_error(context).ok_or(NO_ENGINE)?;
            A::PlayerFatalError
        }
        I::AutoNextDismiss => {
            seat::auto_next_dismiss(context).ok_or(NO_ENGINE)?;
            A::AutoNextDismiss
        }
        I::SkipIntroDismiss { segment_type } => {
            seat::skip_intro_dismiss(context, &segment_type).ok_or(NO_ENGINE)?;
            A::SkipIntroDismiss
        }
        I::RequestPlay { snapshot } => {
            A::RequestPlay(seat::request_play(context, stamp(context, snapshot).as_ref()).ok_or(NO_ENGINE)?)
        }
        I::ChannelMessage { message } => {
            seat::channel_message(context, &message).ok_or(NO_ENGINE)?;
            A::ChannelMessage
        }
        I::ChannelStatus { open } => {
            seat::channel_status(context, open).ok_or(NO_ENGINE)?;
            A::ChannelStatus
        }
        I::ClockSample {
            sent_at,
            server_time,
            received_at,
        } => {
            seat::clock_sample(context, sent_at, server_time, received_at).ok_or(NO_ENGINE)?;
            A::ClockSample
        }
        // Les gestes de séance (direct, serveur) sont rendus par `direct::door` et `server::door` avant d'arriver ici.
        _ => return Err(Refusal("invalid_intent")),
    })
}
