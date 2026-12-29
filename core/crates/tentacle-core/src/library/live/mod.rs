//! LES AJOUTS EN DIRECT — un titre ajouté entre dans « Derniers ajouts » sans
//! changer de page : ce qu'un évènement de Jellyfin fait rafraîchir (`relay`),
//! la socket du compte que le cœur tient en direct (`runtime`), et le canal du
//! serveur Tentacle qu'il tient en mode serveur (`server_channel`), avec ce que ce serveur annonce (`announcements`).

mod announcements;
pub mod channel_door;
#[cfg(test)]
mod channel_door_tests;
pub mod door;
pub mod gesture;
mod health_watch;
pub mod relay;
pub mod runtime;
#[cfg(test)]
mod runtime_tests;
pub mod server_channel;
#[cfg(test)]
mod server_channel_tests;
pub mod session_door;
#[cfg(test)]
mod tests;

use runtime::LiveState;

use crate::context::CoreContext;
use crate::door::Event;
use crate::library::LibraryEvent;

/// La session vient de changer : la veille d'avant (la socket d'un autre compte, le canal d'un autre
/// serveur) s'arrête ; si elle tournait, celle de la nouvelle session prend sa place.
pub(crate) fn session_changed(context: &CoreContext) {
    let ran = context.read_state(|live: &LiveState| live.running) || server_channel::is_running(context);
    if !ran {
        return;
    }
    runtime::stop(context);
    server_channel::stop(context);
    // La panne d'un Jellyfin quitté n'est pas celle du suivant.
    let forgotten = context.with_state(|live: &mut LiveState| {
        let known = std::mem::take(&mut live.health);
        (known != live.health).then_some(live.health)
    });
    if let Some(health) = forgotten {
        context
            .events
            .emit(&Event::Library(LibraryEvent::JellyfinHealth { health }));
    }
    if context.session.current().is_some() && !runtime::start(context) {
        server_channel::start(context);
    }
}
