//! Le MIROIR DU LANCEMENT côté vue (L-7, vague 4L) : le dernier contenu connu d'une demande du premier
//! écran, gardé par le moteur (`session::launch_mirror` : liste fermée, par séance, quatorze jours).
//!
//! Lu D'UN TRAIT : le moteur le relit dans sa base sans attendre (comme la séance au démarrage,
//! `engine_boot.rs`) — la page naît avec son contenu, sans squelette. Écrit à chaque réponse fraîche.
use std::future::Future;
use std::task::{Context, Poll, Waker};

use gpui::App;
use tentacle_client::{SessionAnswer, SessionIntent};

/// Comment une réponse se garde au miroir : le nom de sa demande (dans la liste du moteur) et sa forme
/// texte, aller et retour. Une réponse qui ne s'encode pas, ou un texte qui ne se relit plus (un format
/// d'avant), ne compte pas : la page demande au réseau comme avant.
pub struct Mirror<T> {
    pub slot: String,
    pub encode: fn(&T) -> Option<String>,
    pub decode: fn(&str) -> Option<T>,
}

/// Le dernier contenu connu, s'il est là TOUT DE SUITE (sinon : rien, jamais d'attente).
pub(super) fn read<T>(cx: &App, mirror: &Mirror<T>) -> Option<T> {
    if !super::is_installed(cx) {
        return None;
    }
    let client = super::client(cx);
    let mut asked = Box::pin(client.ask(SessionIntent::MirrorRead {
        slot: mirror.slot.clone(),
    }));
    match asked.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(Ok(SessionAnswer::MirrorRead(Some(body)))) => (mirror.decode)(&body),
        _ => None,
    }
}

/// Garde la réponse fraîche pour le prochain lancement (sans attendre le moteur).
pub(super) fn write<T>(cx: &mut App, slot: &str, encode: fn(&T) -> Option<String>, value: &T) {
    if !super::is_installed(cx) {
        return;
    }
    let Some(body) = encode(value) else { return };
    let client = super::client(cx);
    let slot = slot.to_owned();
    cx.foreground_executor()
        .spawn(async move {
            let _ = client.ask(SessionIntent::MirrorWrite { slot, body }).await;
        })
        .detach();
}
