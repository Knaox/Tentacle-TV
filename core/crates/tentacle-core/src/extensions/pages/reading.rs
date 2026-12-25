//! LA LECTURE PARTAGÉE d'une vue : ceux qui veulent la même au même instant attendent la même requête (un survol l'a
//! demandée, le clic la rejoint), et une vue lue à l'instant se rend telle quelle à qui vient la surveiller. Le dernier
//! qui l'attendait s'en va : la requête s'arrête avec lui.
//!
//! Un geste abouti peut tout changer (`outdated`) : ce qui volait n'est plus partagé, ce qui venait d'être lu non plus.
//! Chaque vue lue est gardée pour le prochain lancement (`kept.rs`), une fois l'écran servi.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::task::{Context, Poll, Waker};

use super::kept;
use super::registry;
use super::request::{Etagged, ViewClientContext, read_view};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::views::ViewDocument;
use crate::host::TaskHandle;

/// Une vue lue depuis moins que cela n'est pas relue par qui vient la surveiller (un survol, puis son clic).
pub const RECENT_MS: i64 = 8_000;
/// Autant de vues récentes au plus.
const RECENTS: usize = 6;
/// La vue s'écrit sur l'appareil après l'image qu'elle vient de changer, jamais pendant.
const KEEP_AFTER_MS: u64 = 400;

/// Ce qu'on demande : une vue, son état, pour ce client.
#[derive(Clone, Debug)]
pub struct ViewAsk {
    pub plugin_id: String,
    pub path: String,
    pub state: BTreeMap<String, String>,
    pub client: ViewClientContext,
}

impl ViewAsk {
    pub fn new(plugin_id: &str, path: &str, state: &BTreeMap<String, String>, client: &ViewClientContext) -> Self {
        Self {
            plugin_id: plugin_id.to_owned(),
            path: path.to_owned(),
            state: state.clone(),
            client: client.clone(),
        }
    }

    /// La clé de cette vue sur l'appareil.
    pub fn key(&self) -> String {
        kept::key_of(&self.plugin_id, &self.path, &self.state, &self.client)
    }

    /// La même, pour ce que ce client dit de lui à cet instant (son fuseau, son écran) et cette séance.
    fn shared_key(&self, owner: Option<&str>) -> String {
        let client = &self.client;
        format!(
            "{}\u{2}{}\u{2}{}\u{2}{}\u{2}{}",
            owner.unwrap_or_default(),
            client.client,
            client.tz.as_deref().unwrap_or_default(),
            client.screen.as_deref().unwrap_or_default(),
            self.key()
        )
    }
}

type Answer = Result<Etagged, Refusal>;

struct Landing {
    answer: RefCell<Option<Answer>>,
    waiting: RefCell<Vec<Waker>>,
    /// La requête : elle s'arrête quand plus personne ne l'attend.
    task: RefCell<Option<TaskHandle>>,
}

impl Drop for Landing {
    fn drop(&mut self) {
        if let Some(task) = self.task.get_mut() {
            task.cancel();
        }
    }
}

/// Une place dans l'attente d'une lecture.
struct Waiting(Rc<Landing>);

impl Future for Waiting {
    type Output = Answer;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Answer> {
        if let Some(answer) = &*self.0.answer.borrow() {
            return Poll::Ready(answer.clone());
        }
        let mut waiting = self.0.waiting.borrow_mut();
        if !waiting.iter().any(|known| known.will_wake(cx.waker())) {
            waiting.push(cx.waker().clone());
        }
        Poll::Pending
    }
}

struct Recent {
    key: String,
    /// La même vue, par l'état qu'elle DÉCLARE : c'est lui que ses relectures renvoient (« la saison 2 » d'une fiche
    /// ouverte sans saison).
    declared: String,
    /// Sa clé sur l'appareil : celle de sa première demande, que la prochaine ouverture redira.
    kept: String,
    at: i64,
    known: Etagged,
}

impl Recent {
    fn is(&self, key: &str) -> bool {
        self.key == key || self.declared == key
    }
}

#[derive(Default)]
struct ReadingState {
    flying: BTreeMap<String, Weak<Landing>>,
    recent: Vec<Recent>,
}

/// Une vue lue, et son âge (0 : elle arrive).
pub struct Read {
    pub view: Rc<ViewDocument>,
    pub age_ms: i64,
}

/// Lit une vue, ou rejoint la lecture en vol ; `recent` : une vue lue à l'instant convient.
pub async fn read(context: &CoreContext, ask: &ViewAsk, recent: bool) -> Result<Read, Refusal> {
    let key = ask.shared_key(kept::owner(context).as_deref());
    let now = context.now_ms();
    if recent && let Some(read) = context.read_state(|state: &ReadingState| recent_of(state, &key, now)) {
        return Ok(read);
    }
    let landing = context
        .read_state(|state: &ReadingState| state.flying.get(&key).and_then(Weak::upgrade))
        .unwrap_or_else(|| fly(context, ask, key));
    let Etagged { view, .. } = Waiting(landing).await?;
    Ok(Read { view, age_ms: 0 })
}

/// Lit une vue à la suite d'un geste, sans partager ni rejoindre rien : l'extension est priée de tout relire.
pub async fn read_fresh(context: &CoreContext, ask: &ViewAsk) -> Result<Rc<ViewDocument>, Refusal> {
    let owner = kept::owner(context);
    let known = known_of(context, &ask.shared_key(owner.as_deref()));
    outdated(context);
    let answer = send(context, ask, true, known.as_ref()).await;
    settle(context, ask, owner, &answer);
    answer.map(|answer| answer.view)
}

async fn send(context: &CoreContext, ask: &ViewAsk, fresh: bool, known: Option<&Etagged>) -> Answer {
    read_view(
        context,
        &ask.plugin_id,
        &ask.path,
        &ask.state,
        &ask.client,
        fresh,
        known,
    )
    .await
}

/// La même vue, lue plus tôt pendant cette séance, quel que soit son âge.
fn known_of(context: &CoreContext, key: &str) -> Option<Etagged> {
    context.read_state(|state: &ReadingState| {
        let found = state.recent.iter().find(|recent| recent.is(key))?;
        Some(found.known.clone())
    })
}

fn recent_of(state: &ReadingState, key: &str, now: i64) -> Option<Read> {
    let found = state.recent.iter().find(|recent| recent.key == key)?;
    let age_ms = now - found.at;
    (0..RECENT_MS).contains(&age_ms).then(|| Read {
        view: found.known.view.clone(),
        age_ms,
    })
}

fn fly(context: &CoreContext, ask: &ViewAsk, key: String) -> Rc<Landing> {
    let landing = Rc::new(Landing {
        answer: RefCell::new(None),
        waiting: RefCell::default(),
        task: RefCell::new(None),
    });
    let mine = Rc::downgrade(&landing);
    context.with_state(|state: &mut ReadingState| {
        state.flying.retain(|_, known| known.strong_count() > 0);
        state.flying.insert(key.clone(), mine.clone());
    });
    let (inner, ask) = (context.clone(), ask.clone());
    let task = context.tasks.spawn(async move {
        let owner = kept::owner(&inner);
        let known = known_of(&inner, &key);
        let answer = send(&inner, &ask, false, known.as_ref()).await;
        let Some(landing) = mine.upgrade() else { return };
        // Un geste a abouti pendant qu'elle volait : ceux qui l'attendent la prennent, personne d'autre.
        let current = inner.with_state(|state: &mut ReadingState| {
            let ours = state.flying.get(&key).is_some_and(|known| Weak::ptr_eq(known, &mine));
            if ours {
                state.flying.remove(&key);
            }
            ours
        });
        if current {
            settle(&inner, &ask, owner, &answer);
        }
        *landing.answer.borrow_mut() = Some(answer);
        for waker in landing.waiting.take() {
            waker.wake();
        }
    });
    *landing.task.borrow_mut() = Some(task);
    landing
}

/// Range une lecture : sous la main, puis sur l'appareil. Une vue que ce compte n'a plus s'oublie.
fn settle(context: &CoreContext, ask: &ViewAsk, owner: Option<String>, answer: &Answer) {
    match answer {
        Ok(known) => {
            let (view, now) = (known.view.clone(), context.now_ms());
            let key = ask.shared_key(owner.as_deref());
            let declared = ViewAsk {
                state: view.state.clone(),
                ..ask.clone()
            };
            let (kept, same) = context.with_state(|state: &mut ReadingState| {
                let before = state.recent.iter().position(|recent| recent.is(&key));
                let before = before.map(|at| state.recent.remove(at));
                let same = before.as_ref().is_some_and(|before| before.known.view == view);
                let (key, kept) = before.map_or_else(|| (key, ask.key()), |before| (before.key, before.kept));
                let recent = Recent {
                    key,
                    declared: declared.shared_key(owner.as_deref()),
                    kept: kept.clone(),
                    at: now,
                    known: known.clone(),
                };
                state.recent.insert(0, recent);
                state.recent.truncate(RECENTS);
                (kept, same)
            });
            // Relue sans rien de neuf : l'appareil a déjà la même.
            if let Some(owner) = owner.filter(|_| !same) {
                keep(context, ask, owner, kept, view);
            }
        }
        Err(Refusal("view_forbidden" | "view_not_found")) => kept::drop_view(context, &ask.key()),
        Err(_) => {}
    }
}

fn keep(context: &CoreContext, ask: &ViewAsk, owner: String, key: String, view: Rc<ViewDocument>) {
    let plugin = registry::known(context).and_then(|plugins| {
        let mut plugins = plugins.into_iter();
        plugins.find(|plugin| plugin.plugin_id == ask.plugin_id)
    });
    if !plugin.is_some_and(|plugin| kept::admitted(&plugin, &ask.path, &ask.state, &view)) {
        return;
    }
    let (inner, plugin_id) = (context.clone(), ask.plugin_id.clone());
    context.tasks.spawn(async move {
        inner.timers.wait(KEEP_AFTER_MS).await;
        if let Ok(body) = serde_json::to_string(&*view) {
            kept::keep_view(&inner, &owner, &key, &plugin_id, &body);
        }
    });
}

/// Un geste vient d'aboutir : rien de ce qui a été demandé avant lui ne sert à qui demande après.
pub fn outdated(context: &CoreContext) {
    context.with_state(|state: &mut ReadingState| {
        state.flying.clear();
        // Leur empreinte vaut encore ; leur fraîcheur, non.
        state.recent.iter_mut().for_each(|recent| recent.at = i64::MIN / 2);
    });
}

#[cfg(test)]
#[path = "reading_tests.rs"]
mod tests;
