//! LES LECTURES EN VOL MISES EN COMMUN (D-32) — le rôle de la déduplication de React Query
//! (`useQuery` : deux composants qui demandent la même clé en même temps ne font partir QU'UNE
//! requête). Ici, au plus bas : une lecture (GET, HEAD) IDENTIQUE à une lecture déjà partie —
//! même adresse, mêmes en-têtes, même délai — attend la réponse de la première au lieu de
//! repartir. Mesuré au banc le 23/11 : l'accueil faisait partir `Views` deux fois, `Resume`
//! trois fois, `home-layout` trois fois, chacune à plein coût chez le serveur.
//!
//! - Jamais par-dessus une ÉCRITURE : chaque écriture qui part ouvre une nouvelle époque, et une
//!   lecture ne rejoint qu'une lecture partie dans la même époque — une lecture demandée après
//!   un geste (« vu », favori) repart toujours, elle ne reçoit jamais l'état d'avant.
//! - Rien n'est GARDÉ : la réponse partagée, la lecture suivante repart (aucune fraîcheur ici ;
//!   c'est l'affaire des vues).
//! - La première lecture abandonnée (sa vue a disparu) : celles qui l'attendaient partent seules.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use crate::host::{HttpRequest, HttpResponse, TransportError};

type Answer = Result<HttpResponse, TransportError>;

enum Flight {
    Pending(Vec<Waker>),
    Done(Answer),
    Abandoned,
}

#[derive(Default)]
pub struct Coalescer {
    flights: RefCell<HashMap<String, Rc<RefCell<Flight>>>>,
    epoch: Cell<u64>,
}

/// Ce qui fait deux lectures « identiques » : tout ce qui part au réseau, et l'époque.
fn key_of(request: &HttpRequest, epoch: u64) -> Option<String> {
    if !request.method.is_read() || request.body.is_some() {
        return None;
    }
    let mut key = format!(
        "{epoch}|{}|{}|{}|{}|{}|{:?}",
        request.method.as_str(),
        request.url,
        request.timeout_ms,
        request.with_credentials,
        request.follow_redirects,
        request.max_response_bytes
    );
    for (name, value) in &request.headers {
        key.push('|');
        key.push_str(name);
        key.push('=');
        key.push_str(value);
    }
    Some(key)
}

/// La première lecture d'une clé : elle rend sa réponse aux autres, ou les libère en tombant.
struct Leader<'a> {
    coalescer: &'a Coalescer,
    key: String,
    flight: Rc<RefCell<Flight>>,
}

impl Leader<'_> {
    fn finish(self, answer: &Answer) {
        let previous = std::mem::replace(&mut *self.flight.borrow_mut(), Flight::Done(answer.clone()));
        wake(previous);
        // `Drop` retire la clé ; la case garde la réponse pour ceux qui l'attendent encore.
    }
}

impl Drop for Leader<'_> {
    fn drop(&mut self) {
        self.coalescer.flights.borrow_mut().remove(&self.key);
        let mut flight = self.flight.borrow_mut();
        if matches!(*flight, Flight::Pending(_)) {
            let previous = std::mem::replace(&mut *flight, Flight::Abandoned);
            drop(flight);
            wake(previous);
        }
    }
}

fn wake(flight: Flight) {
    if let Flight::Pending(wakers) = flight {
        for waker in wakers {
            waker.wake();
        }
    }
}

/// Attendre la réponse d'une lecture déjà partie : `None` si elle a été abandonnée.
struct Follow(Rc<RefCell<Flight>>);

impl Future for Follow {
    type Output = Option<Answer>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut flight = self.0.borrow_mut();
        match &mut *flight {
            Flight::Done(answer) => Poll::Ready(Some(answer.clone())),
            Flight::Abandoned => Poll::Ready(None),
            Flight::Pending(wakers) => {
                if !wakers.iter().any(|waker| waker.will_wake(cx.waker())) {
                    wakers.push(cx.waker().clone());
                }
                Poll::Pending
            }
        }
    }
}

impl Coalescer {
    /// Envoie `request` par `send`, ou rejoint une lecture identique déjà en vol.
    pub async fn send<F, Fut>(&self, request: HttpRequest, send: F) -> Answer
    where
        F: FnOnce(HttpRequest) -> Fut,
        Fut: Future<Output = Answer>,
    {
        if !request.method.is_read() {
            // Une écriture : les lectures parties avant elle ne se partagent plus.
            self.epoch.set(self.epoch.get() + 1);
            return send(request).await;
        }
        let Some(key) = key_of(&request, self.epoch.get()) else {
            return send(request).await;
        };
        let joined = self.flights.borrow().get(&key).cloned();
        if let Some(flight) = joined
            && let Some(answer) = Follow(flight).await
        {
            return answer;
        }
        let flight = Rc::new(RefCell::new(Flight::Pending(Vec::new())));
        self.flights.borrow_mut().insert(key.clone(), flight.clone());
        let leader = Leader {
            coalescer: self,
            key,
            flight,
        };
        let answer = send(request).await;
        leader.finish(&answer);
        answer
    }

    /// Lectures en vol (essais).
    #[cfg(test)]
    pub(crate) fn in_flight(&self) -> usize {
        self.flights.borrow().len()
    }
}

#[cfg(test)]
#[path = "coalesce_tests.rs"]
mod tests;
