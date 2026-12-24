//! Le MIROIR DU LANCEMENT côté vue (L-7, vague 4L) : le dernier contenu connu d'une demande du premier
//! écran, gardé par le moteur (`session::launch_mirror` : liste fermée, par séance, quatorze jours).
//!
//! Lu D'UN TRAIT : le moteur le relit dans sa base sans attendre (comme la séance au démarrage,
//! `engine_boot.rs`) — la page naît avec son contenu, sans squelette. Écrit à chaque réponse fraîche.
use std::future::Future;
use std::rc::Rc;
use std::task::{Poll, Waker};
use std::time::Duration;

use gpui::{App, Context};
use tentacle_client::{Client, Refused, SessionAnswer, SessionIntent};

use super::cache::{self, QueryKey};
use super::resource::Resource;

/// Au lancement, le plus long qu'une relecture attend la première réponse du serveur.
const PATIENCE: Duration = Duration::from_secs(2);

/// Comment une réponse se garde au miroir : le nom de sa demande (dans la liste du moteur) et sa forme
/// texte, aller et retour. Une réponse qui ne s'encode pas, ou un texte qui ne se relit plus (un format
/// d'avant), ne compte pas : la page demande au réseau comme avant.
pub struct Mirror<T> {
    pub slot: String,
    pub encode: fn(&T) -> Option<String>,
    pub decode: fn(&str) -> Option<T>,
}

/// Le dernier contenu connu, s'il est là TOUT DE SUITE (sinon : rien, jamais d'attente).
fn read<T>(cx: &App, mirror: &Mirror<T>) -> Option<T> {
    if !super::is_installed(cx) {
        return None;
    }
    let client = super::client(cx);
    let mut asked = Box::pin(client.ask(SessionIntent::MirrorRead {
        slot: mirror.slot.clone(),
    }));
    match asked.as_mut().poll(&mut std::task::Context::from_waker(Waker::noop())) {
        Poll::Ready(Ok(SessionAnswer::MirrorRead(Some(body)))) => (mirror.decode)(&body),
        _ => None,
    }
}

/// Garde la réponse fraîche pour le prochain lancement (sans attendre le moteur).
fn write<T>(cx: &mut App, slot: &str, encode: fn(&T) -> Option<String>, value: &T) {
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

impl<T: Clone + 'static> Resource<T> {
    /// Comme `cached`, avec le MIROIR DU LANCEMENT (L-7) : à la première visite de l'app, quand le cache
    /// est encore vide, le dernier contenu connu de cette demande (gardé par le moteur au lancement
    /// d'avant) s'affiche D'UN TRAIT — aucun squelette — et la réponse fraîche le remplace ; chaque
    /// réponse fraîche est gardée pour le prochain lancement. Le rafraîchissement ne retient pas
    /// l'arrivée de la page (ce n'est pas un premier chargement).
    ///
    /// Une relecture (`reload`) s'y garde comme la première : au lancement, la séance vide le cache et
    /// l'accueil se relit ainsi — il ne retenait rien, et le premier retour le redemandait en entier.
    pub fn mirrored<V: 'static, Fut>(
        cx: &mut Context<V>,
        key: QueryKey,
        mirror: Mirror<T>,
        fresh: Duration,
        field: fn(&mut V) -> &mut Resource<T>,
        ask: impl FnOnce(Client) -> Fut + 'static,
    ) -> Self
    where
        Fut: Future<Output = Result<T, Refused>> + 'static,
    {
        let (slot, encode, kept) = (mirror.slot.clone(), mirror.encode, key.clone());
        let remembering = move |mut found: Self| {
            found = found.remembering(kept);
            if let Some(remember) = &mut found.remember {
                remember.mirror = Some(Rc::new(move |cx, value| write(cx, &slot, encode, value)));
            }
            found
        };
        let known = cache::read::<T>(&key);
        if let Some((value, age)) = &known
            && *age <= fresh
        {
            return remembering(Self::ready(value.clone()));
        }
        let (from_mirror, shown) = match known {
            Some((value, _)) => (false, Some(value)),
            None => (true, read(cx, &mirror)),
        };
        // Un contenu à montrer, et un serveur qui n'a pas encore dit ce qu'il sait faire : la relecture attend sa
        // réponse — elle fera tout relire, et celle-ci serait jetée. Muet, on demande quand même.
        let early = from_mirror && shown.is_some() && !crate::session::server_known(cx);
        log::debug!(target: "mirror", "{} : gardé {}, relu après la réponse du serveur {early}", mirror.slot, shown.is_some());
        let patience = early.then(|| cx.background_executor().timer(PATIENCE));
        let ask = move |client: Client| async move {
            if let Some(patience) = patience {
                smol::future::or(crate::session::answered(), patience).await;
            }
            ask(client).await
        };
        remembering(Self::shown_then_asked(cx, key, shown, field, ask))
    }
}
