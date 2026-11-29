//! Le TEMPS d'un test : une horloge qui n'avance que quand on le lui dit, et
//! la minuterie qui va avec. Aucun test du cœur n'attend pour de vrai.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use async_trait::async_trait;

use crate::host::{Clock, Sleeper};

/// L'heure murale au départ d'un test : le 12 novembre 2026, 00:00 UTC.
pub const TEST_EPOCH_MS: i64 = 1_794_441_600_000;

struct Inner {
    /// Millisecondes écoulées depuis le début du test.
    elapsed: Cell<u64>,
    /// Les attentes en cours : (échéance, numéro) → qui réveiller.
    sleeps: RefCell<BTreeMap<(u64, u64), Waker>>,
    next_sleep: Cell<u64>,
}

/// Horloge et minuterie de doublure. L'heure murale et l'horloge monotone
/// avancent ensemble.
#[derive(Clone)]
pub struct FakeTime(Rc<Inner>);

impl Default for FakeTime {
    fn default() -> Self {
        Self(Rc::new(Inner {
            elapsed: Cell::new(0),
            sleeps: RefCell::new(BTreeMap::new()),
            next_sleep: Cell::new(0),
        }))
    }
}

impl FakeTime {
    pub fn elapsed_ms(&self) -> u64 {
        self.0.elapsed.get()
    }

    /// L'échéance de la prochaine attente en cours, s'il y en a une.
    pub fn next_deadline(&self) -> Option<u64> {
        self.0.sleeps.borrow().keys().next().map(|(deadline, _)| *deadline)
    }

    /// Porte l'horloge à `elapsed` (jamais en arrière) et réveille les
    /// attentes arrivées à échéance.
    pub fn jump_to(&self, elapsed: u64) {
        if elapsed > self.0.elapsed.get() {
            self.0.elapsed.set(elapsed);
        }
        let now = self.0.elapsed.get();
        let due: Vec<(u64, u64)> = self
            .0
            .sleeps
            .borrow()
            .keys()
            .take_while(|(deadline, _)| *deadline <= now)
            .copied()
            .collect();
        for key in due {
            if let Some(waker) = self.0.sleeps.borrow_mut().remove(&key) {
                waker.wake();
            }
        }
    }
}

impl Clock for FakeTime {
    fn now_ms(&self) -> i64 {
        TEST_EPOCH_MS + self.0.elapsed.get() as i64
    }

    fn monotonic_ms(&self) -> u64 {
        self.0.elapsed.get()
    }
}

#[async_trait(?Send)]
impl Sleeper for FakeTime {
    async fn sleep(&self, delay_ms: u64) {
        let id = self.0.next_sleep.get();
        self.0.next_sleep.set(id + 1);
        Sleep {
            time: self.0.clone(),
            key: (self.0.elapsed.get().saturating_add(delay_ms), id),
        }
        .await;
    }
}

/// Une attente : finie quand l'horloge atteint son échéance. Lâchée avant,
/// elle se retire de la liste (rien ne la réveillera pour rien).
struct Sleep {
    time: Rc<Inner>,
    key: (u64, u64),
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.time.elapsed.get() >= self.key.0 {
            self.time.sleeps.borrow_mut().remove(&self.key);
            return Poll::Ready(());
        }
        self.time.sleeps.borrow_mut().insert(self.key, cx.waker().clone());
        Poll::Pending
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        self.time.sleeps.borrow_mut().remove(&self.key);
    }
}
