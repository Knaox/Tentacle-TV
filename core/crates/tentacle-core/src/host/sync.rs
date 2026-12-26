//! Les petites primitives d'ATTENTE d'un cœur mono-fil : une case à remplir
//! une fois, une file, une course entre deux futurs.
//!
//! Écrites ici plutôt que tirées d'une bibliothèque : le cœur n'a qu'un fil,
//! `Rc` et `RefCell` suffisent, et chaque dépendance se paie en octets dans le
//! module web. Rien ici n'est `Send` — c'est voulu.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

struct SlotState<T> {
    value: Option<T>,
    waker: Option<Waker>,
    abandoned: bool,
}

/// Le côté qui REMPLIT une case (une fois).
pub struct SlotSender<T>(Rc<RefCell<SlotState<T>>>);

/// Le côté qui ATTEND la case : un futur qui rend `Some(valeur)`, ou `None` si
/// celui qui devait la remplir a disparu sans le faire.
pub struct SlotReceiver<T>(Rc<RefCell<SlotState<T>>>);

/// Une case à remplir une fois — la réponse attendue d'une demande.
pub fn slot<T>() -> (SlotSender<T>, SlotReceiver<T>) {
    let state = Rc::new(RefCell::new(SlotState {
        value: None,
        waker: None,
        abandoned: false,
    }));
    (SlotSender(state.clone()), SlotReceiver(state))
}

impl<T> SlotSender<T> {
    pub fn fill(self, value: T) {
        self.0.borrow_mut().value = Some(value);
        // Le `Drop` qui suit réveille celui qui attend.
    }
}

impl<T> Drop for SlotSender<T> {
    fn drop(&mut self) {
        let waker = {
            let mut state = self.0.borrow_mut();
            state.abandoned = true;
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl<T> Future for SlotReceiver<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut state = self.0.borrow_mut();
        if let Some(value) = state.value.take() {
            return Poll::Ready(Some(value));
        }
        if state.abandoned {
            return Poll::Ready(None);
        }
        state.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

struct QueueState<T> {
    items: VecDeque<T>,
    waker: Option<Waker>,
    closed: bool,
}

/// Une FILE sans borne, à un seul lecteur : ce qui arrive (messages d'une
/// socket, évènements d'un domaine) y attend d'être lu, dans l'ordre.
pub struct Queue<T>(Rc<RefCell<QueueState<T>>>);

impl<T> Clone for Queue<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(QueueState {
            items: VecDeque::new(),
            waker: None,
            closed: false,
        })))
    }
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ajoute un élément ; rend `false` (et ne garde rien) si la file est fermée.
    pub fn push(&self, item: T) -> bool {
        let waker = {
            let mut state = self.0.borrow_mut();
            if state.closed {
                return false;
            }
            state.items.push_back(item);
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        true
    }

    /// Ferme la file : ce qui y attend reste lisible, puis `next` rend `None`.
    pub fn close(&self) {
        let waker = {
            let mut state = self.0.borrow_mut();
            state.closed = true;
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    pub fn is_closed(&self) -> bool {
        self.0.borrow().closed
    }

    pub fn len(&self) -> usize {
        self.0.borrow().items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.borrow().items.is_empty()
    }

    /// L'élément suivant ; `None` quand la file est fermée et vide.
    pub async fn next(&self) -> Option<T> {
        poll_fn(|cx| {
            let mut state = self.0.borrow_mut();
            if let Some(item) = state.items.pop_front() {
                return Poll::Ready(Some(item));
            }
            if state.closed {
                return Poll::Ready(None);
            }
            state.waker = Some(cx.waker().clone());
            Poll::Pending
        })
        .await
    }
}

/// Lequel de deux futurs a fini le premier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Either<A, B> {
    First(A),
    Second(B),
}

/// Fait courir deux futurs ; le premier fini l'emporte, l'autre est abandonné.
/// À égalité, le premier nommé gagne.
pub async fn race<A, B>(first: impl Future<Output = A>, second: impl Future<Output = B>) -> Either<A, B> {
    let mut first = pin!(first);
    let mut second = pin!(second);
    poll_fn(|cx| {
        if let Poll::Ready(value) = first.as_mut().poll(cx) {
            return Poll::Ready(Either::First(value));
        }
        if let Poll::Ready(value) = second.as_mut().poll(cx) {
            return Poll::Ready(Either::Second(value));
        }
        Poll::Pending
    })
    .await
}

/// Mène deux futurs de front, et rend les deux résultats.
pub async fn both<A, B>(first: impl Future<Output = A>, second: impl Future<Output = B>) -> (A, B) {
    let mut first = pin!(first);
    let mut second = pin!(second);
    let (mut one, mut two) = (None, None);
    poll_fn(|cx| {
        if one.is_none()
            && let Poll::Ready(value) = first.as_mut().poll(cx)
        {
            one = Some(value);
        }
        if two.is_none()
            && let Poll::Ready(value) = second.as_mut().poll(cx)
        {
            two = Some(value);
        }
        match (one.take(), two.take()) {
            (Some(one), Some(two)) => Poll::Ready((one, two)),
            (rest_one, rest_two) => {
                (one, two) = (rest_one, rest_two);
                Poll::Pending
            }
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::testing::TestHost;

    #[test]
    fn a_slot_wakes_its_reader_when_filled() {
        let host = TestHost::new();
        let (sender, receiver) = slot::<u32>();
        let seen = Rc::new(RefCell::new(None));
        let sink = seen.clone();
        host.spawn(async move { *sink.borrow_mut() = Some(receiver.await) });
        host.settle();
        assert_eq!(*seen.borrow(), None);
        sender.fill(7);
        host.settle();
        assert_eq!(*seen.borrow(), Some(Some(7)));
    }

    #[test]
    fn an_abandoned_slot_answers_none_instead_of_waiting_forever() {
        let host = TestHost::new();
        let (sender, receiver) = slot::<u32>();
        drop(sender);
        assert_eq!(host.block_on(receiver), None);
    }

    #[test]
    fn a_queue_keeps_order_and_ends_when_closed() {
        let host = TestHost::new();
        let queue = Queue::new();
        queue.push("un");
        queue.push("deux");
        queue.close();
        assert!(!queue.push("trois"));
        let reader = queue.clone();
        let read = host.block_on(async move { (reader.next().await, reader.next().await, reader.next().await) });
        assert_eq!(read, (Some("un"), Some("deux"), None));
    }

    #[test]
    fn two_works_run_side_by_side() {
        let host = TestHost::new();
        let timers = host.context().timers.clone();
        let done = host.block_on(async move {
            let slow = async {
                timers.wait(50).await;
                "lent"
            };
            let quick = async {
                timers.wait(20).await;
                "vif"
            };
            both(slow, quick).await
        });
        assert_eq!(done, ("lent", "vif"));
        assert_eq!(host.elapsed_ms(), 50, "le plus long seul se paie");
    }

    #[test]
    fn a_race_is_won_by_the_first_to_finish() {
        let host = TestHost::new();
        let timers = host.context().timers.clone();
        let winner = host.block_on(async move { race(timers.wait(50), timers.wait(20)).await });
        assert_eq!(winner, Either::Second(()));
        assert_eq!(host.elapsed_ms(), 20);
    }
}
