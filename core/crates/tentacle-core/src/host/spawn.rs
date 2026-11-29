//! Les TÂCHES DE FOND du cœur : ce qui continue après qu'une intention a
//! répondu (une minuterie, l'écoute d'une socket, une reprise).
//!
//! L'hôte ne prête qu'une chose, lancer un futur sur le fil du cœur
//! (`Spawner`) ; le cœur y ajoute de quoi ARRÊTER une tâche (`TaskHandle`).

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// Un futur du cœur : jamais `Send`, il reste sur son fil.
pub type LocalTask = Pin<Box<dyn Future<Output = ()>>>;

/// Ce que l'hôte prête pour les tâches de fond : lancer `task` sur le fil du
/// cœur, sans attendre qu'elle finisse.
pub trait Spawner {
    fn spawn(&self, task: LocalTask);
}

#[derive(Default)]
struct TaskState {
    cancelled: Cell<bool>,
    finished: Cell<bool>,
    waker: RefCell<Option<Waker>>,
}

/// La poignée d'une tâche de fond. La lâcher ne l'arrête PAS (elle continue
/// seule) : pour l'arrêter, `cancel`.
#[derive(Clone)]
pub struct TaskHandle(Rc<TaskState>);

impl TaskHandle {
    /// Arrête la tâche : elle ne sera plus poursuivie, ce qu'elle tenait est
    /// lâché. Sans effet si elle a déjà fini.
    pub fn cancel(&self) {
        self.0.cancelled.set(true);
        if let Some(waker) = self.0.waker.borrow_mut().take() {
            waker.wake();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.cancelled.get()
    }

    /// Vrai quand la tâche est allée au bout, ou a été arrêtée.
    pub fn is_finished(&self) -> bool {
        self.0.finished.get()
    }
}

/// Une tâche qu'on peut arrêter : elle regarde le drapeau avant d'avancer.
struct Cancellable {
    state: Rc<TaskState>,
    work: Option<LocalTask>,
}

impl Future for Cancellable {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.state.cancelled.get() {
            // Lâcher le travail maintenant : ce qu'il tient (socket, minuterie) se ferme.
            self.work = None;
            self.state.finished.set(true);
            return Poll::Ready(());
        }
        let Some(work) = self.work.as_mut() else {
            return Poll::Ready(());
        };
        match work.as_mut().poll(cx) {
            Poll::Ready(()) => {
                self.work = None;
                self.state.finished.set(true);
                Poll::Ready(())
            }
            Poll::Pending => {
                *self.state.waker.borrow_mut() = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Le lanceur de tâches du cœur, tel que les domaines s'en servent
/// (`context.tasks`).
#[derive(Clone)]
pub struct Tasks {
    spawner: Rc<dyn Spawner>,
}

impl Tasks {
    pub fn new(spawner: Rc<dyn Spawner>) -> Self {
        Self { spawner }
    }

    /// Lance `work` en tâche de fond et rend de quoi l'arrêter.
    pub fn spawn(&self, work: impl Future<Output = ()> + 'static) -> TaskHandle {
        let state = Rc::new(TaskState::default());
        self.spawner.spawn(Box::pin(Cancellable {
            state: state.clone(),
            work: Some(Box::pin(work)),
        }));
        TaskHandle(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::testing::TestHost;

    #[test]
    fn a_task_runs_to_its_end() {
        let host = TestHost::new();
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        let handle = host.context().tasks.spawn(async move { flag.set(true) });
        assert!(!handle.is_finished());
        host.settle();
        assert!(done.get());
        assert!(handle.is_finished());
    }

    #[test]
    fn a_cancelled_task_stops_and_drops_what_it_held() {
        let host = TestHost::new();
        let context = host.context();
        let held = Rc::new(());
        let inside = held.clone();
        let timers = context.timers.clone();
        let reached = Rc::new(Cell::new(false));
        let flag = reached.clone();
        let handle = context.tasks.spawn(async move {
            let _held = inside;
            timers.wait(1_000).await;
            flag.set(true);
        });
        host.settle();
        assert_eq!(Rc::strong_count(&held), 2);
        handle.cancel();
        host.settle();
        assert!(handle.is_finished());
        assert_eq!(Rc::strong_count(&held), 1, "le travail arrêté est lâché");
        host.advance(2_000);
        assert!(!reached.get(), "une tâche arrêtée ne reprend jamais");
    }
}
