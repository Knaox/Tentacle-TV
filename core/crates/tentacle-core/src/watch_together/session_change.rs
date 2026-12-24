//! LA SESSION CHANGE (autre compte, autre serveur, passage en direct, déconnexion) : tout ce que la
//! séance d'avant tenait s'arrête — le canal du groupe, la séance du serveur Tentacle, la veille des
//! invitations, l'accès connu. Si une séance était ouverte, celle de la nouvelle session s'ouvre.
//!
//! Sans ce geste (jusqu'au 24/12), une app passée d'un serveur Tentacle à Jellyfin en direct sans être
//! relancée gardait DEUX séances : l'écran montrait le groupe Jellyfin, le lecteur écoutait encore la
//! salle — vide — du serveur quitté. Lancer un film n'était dit à personne, « Rejoindre » ouvrait le
//! film sans le synchroniser.

use super::affinity;
use super::chat::runtime as chat;
use super::direct::{channel, invites, state};
use super::drive::seat;
use super::server::runtime;
use super::{journal, lobby};
use crate::context::CoreContext;
use crate::session::SessionMode;

pub(crate) fn session_changed(context: &CoreContext) {
    let open = runtime::is_open(context) || invites::is_watching(context);
    let in_direct = state::is_running(context);
    if in_direct {
        // Jellyfin sort l'ancien compte du groupe à la chute de sa socket : rien à lui dire.
        channel::stop(context);
    }
    lobby::forget_access(context);
    invites::forget(context);
    if open {
        runtime::forget(context);
    }
    // Le fil et l'affinité d'une salle ne se lisent pas sous un autre compte.
    chat::on_room(context, None);
    affinity::on_room(context, None);
    // Un lecteur ouvert n'est plus dans aucune séance.
    let _ = seat::rerender(context);
    if open || in_direct {
        journal::note(format_args!(
            "session changée : la séance d'avant est fermée (en direct : {in_direct})"
        ));
    }
    if !open {
        return;
    }
    match context.session.mode() {
        Some(SessionMode::Direct) => {
            invites::watch(context);
            runtime::say(context, Vec::new(), None, None);
        }
        Some(SessionMode::Server) => {
            let task = context.clone();
            context.tasks.spawn(async move {
                let _ = runtime::open(&task).await;
            });
        }
        None => {}
    }
}
