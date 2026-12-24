//! LA LIGNE : la socket de Jellyfin tenue ouverte tant que le canal tourne.
//! La tenue est celle de la bibliothèque (`library::live::runtime`) — réponse à
//! `ForceKeepAlive`, rouverte après 1 s, 2 s… 30 s au plus —, en plus serré : un
//! `KeepAlive` toutes les 10 s (Jellyfin y répond), refermée après 25 s de
//! silence. Une socket morte sans l'avoir dit laissait l'appareil sourd une
//! minute et demie : le film partait sans lui (24/12).

use std::rc::Rc;

use super::super::drive::seat;
use super::super::journal;
use super::channel::{KEEP_ALIVE, on_message};
use super::outbox;
use super::state::{WtDirect, is_current};
use crate::context::CoreContext;
use crate::host::sync::{Either, race};
use crate::host::{CloseCause, Socket, SocketEvent, SocketMessage};

const INITIAL_BACKOFF_MS: u64 = 1_000;
const MAX_BACKOFF_MS: u64 = 30_000;
const KEEP_ALIVE_MS: u64 = 10_000;
const SILENCE_MAX_MS: u64 = 25_000;
/// L'heure murale a couru d'autant de plus que l'horloge du processus : le Mac a dormi, la socket est morte.
const SLEPT_MS: u64 = 20_000;

/// La boucle de la socket : ouvrir, servir, rouvrir — tant que le canal est celui-ci.
pub(super) async fn watch(context: CoreContext, generation: u64) {
    let mut backoff = INITIAL_BACKOFF_MS;
    while is_current(&context, generation) {
        let Some(request) = context.jellyfin().ok().and_then(|jellyfin| jellyfin.socket_request()) else {
            break;
        };
        let opened = context.host.sockets.connect(request).await;
        if let Err(error) = &opened {
            journal::alert(format_args!("socket : ouverture refusée ({error:?})"));
        }
        if let Ok(socket) = opened {
            if !is_current(&context, generation) {
                socket.close(1000);
                break;
            }
            backoff = INITIAL_BACKOFF_MS;
            journal::note(format_args!("socket : ouverte"));
            context.with_state(|direct: &mut WtDirect| direct.socket = Some(socket.clone()));
            // Parler le premier : Jellyfin ne remet un message qu'à la socket de l'appareil qui a parlé en
            // dernier — sans quoi l'entrée dans le groupe pouvait partir vers l'autre (la bibliothèque), morte.
            let _ = socket.send(SocketMessage::Text(KEEP_ALIVE.to_owned()));
            // Une REouverture : Jellyfin a sorti l'appareil du groupe à la chute de sa socket, sans
            // rien pouvoir lui en dire. Il y revient (hors d'un groupe : rien à porter), PUIS le
            // moteur redit où en est son lecteur.
            outbox::carry(&context, outbox::restore(&context));
            seat::channel_status(&context, true);
            let why = serve(&context, generation, &socket).await;
            journal::note(format_args!("socket : fermée ({why})"));
            if !is_current(&context, generation) {
                break; // Remplacée (`reopen`) ou arrêtée : la suivante a déjà sa place.
            }
            context.with_state(|direct: &mut WtDirect| direct.socket = None);
            seat::channel_status(&context, false);
        }
        if !is_current(&context, generation) {
            break;
        }
        context.timers.wait(backoff).await;
        backoff = (backoff * 2).min(MAX_BACKOFF_MS);
    }
}

/// Sert une socket ouverte jusqu'à sa fin (ou 25 s de silence, ou un réveil du Mac) ; rend pourquoi.
async fn serve(context: &CoreContext, generation: u64, socket: &Rc<dyn Socket>) -> &'static str {
    let clock = &context.host.clock;
    let drift = || clock.now_ms() - i64::try_from(clock.monotonic_ms()).unwrap_or(0);
    let awake = drift();
    let mut last_message = clock.monotonic_ms();
    let mut next_keep_alive = last_message + KEEP_ALIVE_MS;
    loop {
        let wait = next_keep_alive.saturating_sub(clock.monotonic_ms());
        match race(socket.receive(), context.timers.wait(wait)).await {
            Either::First(SocketEvent::Closed(close)) => {
                return match close.cause {
                    CloseCause::Local => "par l'app",
                    CloseCause::Remote => "par Jellyfin ou son proxy",
                    CloseCause::Lost => "perdue",
                };
            }
            Either::First(SocketEvent::Message(message)) => {
                last_message = clock.monotonic_ms();
                if !is_current(context, generation) {
                    socket.close(1000);
                    return "remplacée";
                }
                context.with_state(|direct: &mut WtDirect| direct.heard += 1);
                if let Some(text) = message.as_text() {
                    on_message(context, socket, text);
                }
            }
            Either::Second(()) => {
                let now = clock.monotonic_ms();
                let slept = drift().saturating_sub(awake) > SLEPT_MS as i64;
                let silent = now.saturating_sub(last_message) > SILENCE_MAX_MS;
                if !is_current(context, generation) || silent || slept {
                    socket.close(1000);
                    return if slept { "le Mac a dormi" } else { "muette" };
                }
                let _ = socket.send(SocketMessage::Text(KEEP_ALIVE.to_owned()));
                next_keep_alive = now + KEEP_ALIVE_MS;
            }
        }
    }
}
