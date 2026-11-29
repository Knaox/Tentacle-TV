//! La MINUTERIE du cœur : attendre, borner une attente, faire plus tard,
//! répéter, annuler — sur l'horloge INJECTÉE, jamais celle du système.
//!
//! L'hôte ne prête qu'une primitive, dormir (`Sleeper`) : `tokio` en natif,
//! `setTimeout` dans la page et sous Node, une horloge qu'on avance à la main
//! dans les tests (`host::testing`). Tout le reste se bâtit ici, une fois.

use std::future::Future;
use std::rc::Rc;

use async_trait::async_trait;

use super::Clock;
use super::spawn::{TaskHandle, Tasks};
use super::sync::{Either, race};

/// Ce que l'hôte prête pour le temps qui passe : rendre la main après
/// `delay_ms` millisecondes. Lâcher le futur annule l'attente.
#[async_trait(?Send)]
pub trait Sleeper {
    async fn sleep(&self, delay_ms: u64);
}

/// Le délai d'une attente bornée est passé avant que le travail ne finisse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Elapsed;

/// La minuterie telle que les domaines s'en servent (`context.timers`).
#[derive(Clone)]
pub struct Timers {
    clock: Rc<dyn Clock>,
    sleeper: Rc<dyn Sleeper>,
    tasks: Tasks,
}

impl Timers {
    pub fn new(clock: Rc<dyn Clock>, sleeper: Rc<dyn Sleeper>, tasks: Tasks) -> Self {
        Self { clock, sleeper, tasks }
    }

    /// Attend `delay_ms` millisecondes.
    pub async fn wait(&self, delay_ms: u64) {
        self.sleeper.sleep(delay_ms).await;
    }

    /// Mène `work` au bout, ou renonce après `delay_ms` (`Err(Elapsed)`) :
    /// le travail abandonné est lâché.
    pub async fn timeout<T>(&self, delay_ms: u64, work: impl Future<Output = T>) -> Result<T, Elapsed> {
        match race(work, self.wait(delay_ms)).await {
            Either::First(value) => Ok(value),
            Either::Second(()) => Err(Elapsed),
        }
    }

    /// Fait `action` UNE fois, dans `delay_ms` — le `setTimeout` du moteur
    /// d'avant. `cancel` sur la poignée l'en empêche.
    pub fn after(&self, delay_ms: u64, action: impl FnOnce() + 'static) -> TaskHandle {
        let timers = self.clone();
        self.tasks.spawn(async move {
            timers.wait(delay_ms).await;
            action();
        })
    }

    /// Fait `action` toutes les `period_ms`, la première fois dans une
    /// période — le `setInterval` du moteur d'avant —, jusqu'à `cancel`.
    ///
    /// Les échéances suivent l'horloge monotone (elles ne dérivent pas avec le
    /// temps que prend `action`) ; après un long gel (appareil en veille), les
    /// tours manqués ne sont PAS rattrapés en rafale : un seul, puis le rythme.
    pub fn every(&self, period_ms: u64, mut action: impl FnMut() + 'static) -> TaskHandle {
        let timers = self.clone();
        let period = period_ms.max(1);
        self.tasks.spawn(async move {
            let mut deadline = timers.clock.monotonic_ms().saturating_add(period);
            loop {
                let now = timers.clock.monotonic_ms();
                timers.wait(deadline.saturating_sub(now)).await;
                action();
                deadline = next_deadline(deadline, period, timers.clock.monotonic_ms());
            }
        })
    }
}

/// L'échéance d'après : la suivante sur la grille, la première qui soit
/// encore à venir.
fn next_deadline(previous: u64, period: u64, now: u64) -> u64 {
    let next = previous.saturating_add(period);
    if next > now {
        return next;
    }
    // En retard de plus d'une période : sauter les tours manqués.
    let missed = (now - next) / period + 1;
    next.saturating_add(missed.saturating_mul(period))
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use super::*;
    use crate::host::testing::TestHost;

    #[test]
    fn waiting_takes_the_time_asked_on_the_injected_clock() {
        let host = TestHost::new();
        let timers = host.context().timers.clone();
        let started = host.now_ms();
        host.block_on(async move { timers.wait(1_500).await });
        assert_eq!(host.elapsed_ms(), 1_500);
        assert_eq!(host.now_ms() - started, 1_500, "l'heure murale avance avec la monotone");
    }

    #[test]
    fn a_bounded_wait_gives_up_and_a_fast_work_wins() {
        let host = TestHost::new();
        let timers = host.context().timers.clone();
        let (slow, fast) = host.block_on(async move {
            let slow = timers.timeout(100, timers.wait(5_000)).await;
            let fast = timers.timeout(100, async { 42 }).await;
            (slow, fast)
        });
        assert_eq!(slow, Err(Elapsed));
        assert_eq!(fast, Ok(42));
        assert_eq!(host.elapsed_ms(), 100, "l'attente abandonnée ne retient plus rien");
    }

    #[test]
    fn a_delayed_action_runs_once_unless_cancelled() {
        let host = TestHost::new();
        let timers = host.context().timers.clone();
        let count = Rc::new(Cell::new(0));
        let (first, second) = (count.clone(), count.clone());
        timers.after(300, move || first.set(first.get() + 1));
        let cancelled = timers.after(300, move || second.set(second.get() + 10));
        host.advance(299);
        assert_eq!(count.get(), 0);
        cancelled.cancel();
        host.advance(1);
        assert_eq!(count.get(), 1);
        host.advance(10_000);
        assert_eq!(count.get(), 1);
    }

    #[test]
    fn a_repeated_action_ticks_on_the_grid_until_cancelled() {
        let host = TestHost::new();
        let timers = host.context().timers.clone();
        let ticks = Rc::new(RefCell::new(Vec::new()));
        let (sink, probe) = (ticks.clone(), host.clone());
        let handle = timers.every(1_000, move || sink.borrow_mut().push(probe.elapsed_ms()));
        host.advance(3_500);
        assert_eq!(*ticks.borrow(), vec![1_000, 2_000, 3_000]);
        handle.cancel();
        host.advance(5_000);
        assert_eq!(ticks.borrow().len(), 3);
    }

    #[test]
    fn missed_ticks_are_skipped_not_replayed_in_a_burst() {
        assert_eq!(next_deadline(1_000, 1_000, 1_000), 2_000);
        assert_eq!(next_deadline(1_000, 1_000, 1_999), 2_000);
        // Réveil 4,2 périodes trop tard : le tour suivant est le premier à venir.
        assert_eq!(next_deadline(1_000, 1_000, 6_200), 7_000);
        assert_eq!(next_deadline(1_000, 1_000, 2_000), 3_000);
    }
}
