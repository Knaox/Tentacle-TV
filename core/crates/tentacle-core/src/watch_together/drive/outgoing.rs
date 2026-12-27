//! Ce qui sort d'un pas du moteur : vers le lecteur, vers la salle.

use super::super::WatchTogetherEvent;
use super::super::engine::EngineOutput;
use super::super::{direct, server};
use super::snapshot::PlayerCommand;
use crate::context::CoreContext;
use crate::door::Event;

/// Ce qui sort d'un pas : les ordres au lecteur vont au client ; ce que le moteur dit au groupe va au
/// canal — celui du cœur en direct (SyncPlay), sinon la socket que le client tient encore.
pub(super) fn emit(context: &CoreContext, outputs: Vec<EngineOutput>, commands: Vec<PlayerCommand>) {
    let say = |event: WatchTogetherEvent| context.events.emit(&Event::WatchTogether(event));
    for command in commands {
        // Une séance de lecture du moteur tient la place : l'ordre est à elle. Sinon, au client.
        if !crate::playback::session::obey_room(context, command) {
            say(WatchTogetherEvent::PlayerCommand { command });
        }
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
