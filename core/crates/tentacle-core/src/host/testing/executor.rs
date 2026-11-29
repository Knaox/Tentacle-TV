//! Un EXÉCUTEUR de test : un seul fil, aucun hasard. Les tâches n'avancent
//! que quand le test le dit (`settle`), dans l'ordre où elles ont été
//! réveillées — deux passages du même test font exactement la même chose.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

use crate::host::{LocalTask, Spawner};

/// Garde-fou : une tâche qui se réveille elle-même sans fin arrête le test au
/// lieu de le figer.
const MAX_POLLS_PER_SETTLE: usize = 1_000_000;

/// Les tâches prêtes à avancer. Seule cette file est partagée avec les
/// réveils (`Waker` exige `Send + Sync`) ; les tâches, elles, ne quittent
/// jamais le fil du test.
#[derive(Default)]
struct ReadyQueue(Mutex<VecDeque<usize>>);

impl ReadyQueue {
    fn push(&self, id: usize) {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push_back(id);
    }

    fn pop(&self) -> Option<usize> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .pop_front()
    }
}

struct TaskWaker {
    id: usize,
    ready: Arc<ReadyQueue>,
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.ready.push(self.id);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.ready.push(self.id);
    }
}

#[derive(Default)]
struct Inner {
    /// Une case par tâche lancée ; `None` : finie, ou en train d'avancer.
    tasks: RefCell<Vec<Option<LocalTask>>>,
    ready: Arc<ReadyQueue>,
    polls: Cell<usize>,
}

#[derive(Clone, Default)]
pub struct TestExecutor(Rc<Inner>);

impl Spawner for TestExecutor {
    fn spawn(&self, task: LocalTask) {
        let id = {
            let mut tasks = self.0.tasks.borrow_mut();
            tasks.push(Some(task));
            tasks.len() - 1
        };
        self.0.ready.push(id);
    }
}

impl TestExecutor {
    /// Fait avancer toutes les tâches prêtes, jusqu'à ce que plus aucune ne
    /// puisse bouger sans que le temps passe ou qu'une réponse arrive.
    pub fn settle(&self) {
        let mut polls = 0_usize;
        while let Some(id) = self.0.ready.pop() {
            // La tâche sort de sa case le temps d'avancer : elle peut en lancer d'autres.
            let Some(mut task) = self.0.tasks.borrow_mut().get_mut(id).and_then(Option::take) else {
                continue;
            };
            let waker = Waker::from(Arc::new(TaskWaker {
                id,
                ready: self.0.ready.clone(),
            }));
            if task.as_mut().poll(&mut Context::from_waker(&waker)) == Poll::Pending {
                self.0.tasks.borrow_mut()[id] = Some(task);
            }
            polls += 1;
            assert!(
                polls < MAX_POLLS_PER_SETTLE,
                "une tâche se réveille sans fin : le test tournerait pour toujours"
            );
        }
        self.0.polls.set(self.0.polls.get() + polls);
    }

    /// Le nombre de tâches encore en vie (lancées et pas finies).
    pub fn alive(&self) -> usize {
        self.0.tasks.borrow().iter().filter(|task| task.is_some()).count()
    }
}
