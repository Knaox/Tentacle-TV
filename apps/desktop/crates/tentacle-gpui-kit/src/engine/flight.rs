//! Une demande EN VOL, partagée : tous ceux qui veulent la même réponse attendent la même demande.
//!
//! Un survol a déjà demandé la page qu'un clic ouvre, une adresse se replie sur une autre qui lit la même
//! chose (`/settings` → sa première rubrique) : sans ceci, la seconde page repartait de zéro — un
//! aller-retour de plus vers un serveur lointain. La demande vit tant que quelqu'un l'attend ; le dernier
//! parti, elle est annulée. Sa réponse n'entre au cache que si rien ne l'a rendue fausse entre-temps
//! (`invalidate`, un changement de compte).
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::task::{Context, Poll, Waker};

use gpui::{App, Task};
use tentacle_client::{Client, Refused};

use super::cache::{QueryKey, Standing};

/// La réponse, et ce qu'elle vaut à son arrivée.
pub(super) type Answer<T> = (Result<T, Refused>, Standing);

struct Landing<T> {
    answer: RefCell<Option<Answer<T>>>,
    waiting: RefCell<Vec<Waker>>,
    /// La demande elle-même : elle tombe avec le dernier qui l'attend.
    task: RefCell<Option<Task<()>>>,
}

/// Une place dans l'attente d'une demande.
pub(super) struct Flight<T> {
    landing: Rc<Landing<T>>,
}

thread_local! {
    static FLYING: RefCell<HashMap<QueryKey, Weak<dyn Any>>> = RefCell::new(HashMap::new());
}

fn landing_of<T: 'static>(key: &QueryKey) -> Option<Rc<Landing<T>>> {
    let known = FLYING.with_borrow(|flying| flying.get(key).cloned())?;
    let landing = known.upgrade()?.downcast::<Landing<T>>().ok()?;
    let flying = landing.answer.borrow().is_none();
    flying.then_some(landing)
}

/// Cette demande est-elle en vol ?
pub(super) fn flying<T: 'static>(key: &QueryKey) -> bool {
    landing_of::<T>(key).is_some()
}

/// La réponse qui arrivera sous cette clé ne vaut plus : elle n'entrera pas au cache, et la prochaine
/// demande repart.
pub(super) fn forget(matches: impl Fn(&QueryKey) -> bool) {
    FLYING.with_borrow_mut(|flying| flying.retain(|key, _| !matches(key)));
}

/// Attend cette demande : celle déjà en vol, sinon elle part. Sa réponse entre au cache, une fois.
pub(super) fn join<T: Clone + 'static, Fut>(
    cx: &mut App,
    key: &QueryKey,
    ask: impl FnOnce(Client) -> Fut + 'static,
) -> Flight<T>
where
    Fut: Future<Output = Result<T, Refused>> + 'static,
{
    let client = super::client(cx);
    fly(cx, key, move || ask(client))
}

fn fly<T: Clone + 'static, Fut>(cx: &mut App, key: &QueryKey, ask: impl FnOnce() -> Fut + 'static) -> Flight<T>
where
    Fut: Future<Output = Result<T, Refused>> + 'static,
{
    if let Some(landing) = landing_of::<T>(key) {
        return Flight { landing };
    }
    let landing = Rc::new(Landing {
        answer: RefCell::new(None),
        waiting: RefCell::default(),
        task: RefCell::new(None),
    });
    let shared: Rc<dyn Any> = landing.clone();
    FLYING.with_borrow_mut(|flying| {
        flying.retain(|_, known| known.strong_count() > 0);
        flying.insert(key.clone(), Rc::downgrade(&shared));
    });
    let (mine, key, asked) = (Rc::downgrade(&landing), key.clone(), super::cache::asking());
    let task = cx.spawn(async move |_| {
        let answer = ask().await;
        let Some(landing) = mine.upgrade() else { return };
        let shared: Rc<dyn Any> = landing.clone();
        let current = FLYING.with_borrow_mut(|flying| {
            let ours = (flying.get(&key)).is_some_and(|known| Weak::ptr_eq(known, &Rc::downgrade(&shared)));
            if ours {
                flying.remove(&key);
            }
            ours
        });
        let standing = match asked.standing() {
            Standing::Good if !current => Standing::Outdated,
            standing => standing,
        };
        if let (Standing::Good, Ok(value)) = (standing, &answer) {
            super::cache::write(&key, value.clone());
        }
        *landing.answer.borrow_mut() = Some((answer, standing));
        for waker in landing.waiting.take() {
            waker.wake();
        }
    });
    *landing.task.borrow_mut() = Some(task);
    Flight { landing }
}

impl<T: Clone> Future for Flight<T> {
    type Output = Answer<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if let Some(answer) = &*self.landing.answer.borrow() {
            return Poll::Ready(answer.clone());
        }
        let mut waiting = self.landing.waiting.borrow_mut();
        if !waiting.iter().any(|known| known.will_wake(cx.waker())) {
            waiting.push(cx.waker().clone());
        }
        Poll::Pending
    }
}

#[cfg(test)]
#[path = "flight_tests.rs"]
mod tests;
