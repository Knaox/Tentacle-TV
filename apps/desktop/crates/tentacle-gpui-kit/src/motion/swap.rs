//! L'UN CHASSE L'AUTRE : à la même place, un titre en remplace un autre (« Au hasard », « Ou bien »). Celui d'avant
//! s'en va d'un côté, le neuf arrive de l'autre ; aucun n'attend l'autre, et un troisième demandé en route les chasse
//! tous les deux.
//!
//! ```ignore
//! self.swap.follow(titre.map(|t| (t.id.as_str(), t.clone())), TURN, window, cx);      // au rendu, ce qu'on montre
//! let ghost = self.swap.ghost().map(|(key, old)| mover(key, scène(old, sans geste)));  // dessous, le temps de partir
//! let now = mover(self.swap.key(), scène(titre));
//! ```
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, EntityId, Task, Window};

use super::mover::{self, Go, Pose};
use super::spring::slowed;

/// D'où vient le neuf, où part l'ancien, comment ; et le premier, quand il n'y avait rien.
#[derive(Clone, Copy, Debug)]
pub struct Turn {
    pub enters: Pose,
    pub leaves: Pose,
    pub how: Go,
    pub born: Pose,
}

/// Le temps qu'un ancien reste dessiné : son fondu est fini.
const GONE: Duration = Duration::from_millis(460);

pub struct Swap<T> {
    salt: u64,
    turn: u64,
    now: Option<(String, T)>,
    old: Option<(u64, T)>,
    gone: Rc<Cell<bool>>,
    sweep: Option<Task<()>>,
    /// Rien n'a encore été montré : le premier rendu se pose sans mouvement.
    started: bool,
}

impl<T: Clone + 'static> Swap<T> {
    pub fn new(owner: EntityId, name: &str) -> Self {
        Self {
            salt: mover::key(("swap", owner, name)),
            turn: 0,
            now: None,
            old: None,
            gone: Rc::default(),
            sweep: None,
            started: false,
        }
    }

    /// La clé de celui qu'on montre.
    pub fn key(&self) -> u64 {
        mover::key((self.salt, self.turn))
    }

    /// Celui qui s'en va, et sa clé.
    pub fn ghost(&self) -> Option<(u64, &T)> {
        self.old.as_ref().map(|(key, old)| (*key, old))
    }

    /// Ce qu'on montre à cette image : son identité, et de quoi le redessiner quand il s'en ira. Rend vrai quand il
    /// vient de changer.
    pub fn follow(&mut self, now: Option<(&str, T)>, turn: Turn, window: &mut Window, cx: &mut App) -> bool {
        if self.gone.take() {
            self.old = None;
        }
        let first = !std::mem::replace(&mut self.started, true);
        let same = self.now.as_ref().map(|(id, _)| id.as_str()) == now.as_ref().map(|(id, _)| *id);
        if same {
            // Le même titre, relu : c'est cette version-là qui s'en ira.
            if let (Some((_, kept)), Some((_, fresh))) = (&mut self.now, now) {
                *kept = fresh;
            }
            return false;
        }
        let before = std::mem::replace(&mut self.now, now.map(|(id, value)| (id.to_owned(), value)));
        if first {
            return false;
        }
        if let Some((key, _)) = self.old.take() {
            mover::forget(key, window, cx);
        }
        let (left, key) = (before.is_some(), self.key());
        if let Some((_, old)) = before {
            self.old = Some((key, old));
            mover::go(key, turn.leaves, turn.how, window, cx);
            self.sweep_later(key, window, cx);
        }
        self.turn += 1;
        if self.now.is_some() {
            let from = if left { turn.enters } else { turn.born };
            mover::leave_from(self.key(), from, turn.how, window, cx);
        }
        true
    }

    fn sweep_later(&mut self, key: u64, window: &mut Window, cx: &mut App) {
        let (view, gone) = (window.current_view(), Rc::new(Cell::new(false)));
        self.gone = gone.clone();
        self.sweep = Some(window.spawn(cx, async move |cx| {
            cx.background_executor().timer(GONE.mul_f32(slowed())).await;
            let _ = cx.update(|window, cx| {
                gone.set(true);
                mover::forget(key, window, cx);
                cx.notify(view);
            });
        }));
    }
}
