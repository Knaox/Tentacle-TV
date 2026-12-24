//! LA FILE des titres gardés, pour toute l'app : ce que l'appareil garde, ce qui arrive, et où en est le LOT
//! entier. Une seule entité, née avec le pilote : l'anneau de la colonne la suit page fermée, la page la lit.
//!
//! L'avancement du lot est la règle du moteur (`advance_queue_lot`) : il compte ce qui est déjà arrivé et ne
//! recule pas tant que les mêmes titres sont en route. Ici, on lui donne ce qu'on mesure et on garde sa mémoire.
//!
//! Deux nouvelles, pour ne redessiner que ce qui change : `List` (un titre entre, sort, change d'état) et
//! `Progress` (des octets de plus, quatre fois par seconde au plus).
pub mod gestures;
pub mod group;
mod lot;
pub mod outlook;
pub mod pictures;
pub mod rate;

use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, AppContext, Context, Entity, EventEmitter, Global, Subscription, Task};
use tentacle_client::{Event, OfflineEvent, OfflineListEntry, OfflineStatus};
use tentacle_core::offline::rules::catalog::{OfflineQueueLot, OfflineQueueLotProgress};
use tentacle_gpui_kit::{bar, engine, session};

use crate::ask::{self, Kept};
use lot::keep_ahead;
pub(crate) use lot::step;
use pictures::Pictures;
use rate::Rates;

/// Au plus une annonce d'avancement par quart de seconde.
const BREATH: Duration = Duration::from_millis(250);
/// La clé du lot entier parmi les débits (les titres comptent à partir de un).
const LOT: i64 = -1;
/// Plus rien n'arrive : un dernier regard, pour que le débit d'avant ne reste pas écrit.
const SETTLED: Duration = Duration::from_millis(6_500);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueNews {
    List,
    Progress,
}

#[derive(Default)]
pub struct Queue {
    entries: Rc<Vec<OfflineListEntry>>,
    used: Option<i64>,
    /// La liste a été lue au moins une fois ; `failed` : la dernière lecture a échoué.
    known: bool,
    failed: bool,
    lot: Option<OfflineQueueLot>,
    progress: Option<OfflineQueueLotProgress>,
    rates: Rates,
    /// Les titres du dernier lot, arrivés pendant que l'app tournait (« C'est prêt »).
    arrived: Vec<i64>,
    /// Un geste sur toute la file est en route.
    pub(crate) busy: bool,
    pub(crate) pictures: Pictures,
    loading: Option<Task<()>>,
    again: bool,
    breath: Option<Task<()>>,
    settle: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<QueueNews> for Queue {}

struct Handle(Entity<Queue>);

impl Global for Handle {}

/// La file, créée à la première demande.
pub fn shared(cx: &mut App) -> Entity<Queue> {
    if let Some(known) = cx.try_global::<Handle>() {
        return known.0.clone();
    }
    let queue = cx.new(|cx| {
        let events = engine::on_event(cx, |queue: &mut Queue, event, cx| match event {
            Event::Offline(OfflineEvent::Changed) => queue.reload(cx),
            Event::Offline(OfflineEvent::Progress {
                file_id,
                bytes_done,
                expected_size,
            }) => queue.advance(*file_id, *bytes_done, *expected_size, cx),
            _ => {}
        });
        // Un autre compte : ce qu'il garde, pas ce que gardait le précédent.
        let account = session::observe(cx, |queue: &mut Queue, cx| queue.reload(cx));
        let mut queue = Queue {
            _subscriptions: vec![events, account],
            ..Queue::default()
        };
        queue.reload(cx);
        queue
    });
    cx.set_global(Handle(queue.clone()));
    queue
}

/// Le moteur vient d'ouvrir sa base : la file se relit.
pub fn refresh(cx: &mut App) {
    shared(cx).update(cx, |queue, cx| queue.reload(cx));
}

impl Queue {
    pub fn entries(&self) -> &Rc<Vec<OfflineListEntry>> {
        &self.entries
    }

    pub fn used(&self) -> Option<i64> {
        self.used
    }

    pub fn known(&self) -> bool {
        self.known
    }

    /// La liste n'a jamais pu être lue.
    pub fn unreadable(&self) -> bool {
        self.failed && !self.known
    }

    pub fn lot(&self) -> Option<&OfflineQueueLot> {
        self.lot.as_ref()
    }

    pub fn progress(&self) -> Option<&OfflineQueueLotProgress> {
        self.progress.as_ref()
    }

    /// Où en est la file ; `leader` : le titre qui faisait la scène.
    pub fn outlook(&self, leader: Option<i64>) -> Option<outlook::Outlook> {
        let pace = self.rates.of(LOT, Instant::now());
        outlook::of(&self.entries, self.progress.as_ref(), pace, leader)
    }

    pub fn rates(&self) -> &Rates {
        &self.rates
    }

    /// Les titres du dernier lot, tout juste arrivés.
    pub fn arrived(&self) -> Vec<&OfflineListEntry> {
        (self.entries.iter())
            .filter(|entry| self.arrived.contains(&entry.file.id))
            .collect()
    }

    /// « C'est prêt » a été lu : la page est quittée, ou refermée d'un geste.
    pub fn seen(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.arrived).is_empty() {
            cx.emit(QueueNews::List);
        }
    }

    /// Relit la liste ; pendant une lecture, une seule autre attend son tour.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        if self.loading.is_some() {
            self.again = true;
            return;
        }
        if !engine::is_installed(cx) {
            return;
        }
        let client = engine::client(cx);
        self.loading = Some(cx.spawn(async move |queue, cx| {
            let kept = ask::kept(client).await;
            queue
                .update(cx, |queue, cx| {
                    queue.loading = None;
                    queue.take(kept.ok(), cx);
                    if std::mem::take(&mut queue.again) {
                        queue.reload(cx);
                    }
                })
                .ok();
        }));
    }

    fn take(&mut self, kept: Option<Kept>, cx: &mut Context<Self>) {
        let Some(kept) = kept else {
            self.failed = true;
            cx.emit(QueueNews::List);
            return;
        };
        let entries = keep_ahead(&self.entries, kept.entries);
        let same = self.known && *self.entries == entries && self.used == kept.used_bytes;
        (self.known, self.failed, self.used) = (true, false, kept.used_bytes);
        if same {
            return;
        }
        self.rates.keep(|id| {
            id == LOT
                || (entries.iter()).any(|entry| entry.file.id == id && entry.file.status == OfflineStatus::Downloading)
        });
        self.pictures.forget_disk();
        self.entries = Rc::new(entries);
        self.measure(cx);
        cx.emit(QueueNews::List);
    }

    /// Des octets de plus sur un titre.
    fn advance(&mut self, file_id: i64, bytes_done: i64, expected: Option<i64>, cx: &mut Context<Self>) {
        let entries = Rc::make_mut(&mut self.entries);
        let Some(entry) = entries.iter_mut().find(|entry| entry.file.id == file_id) else {
            return;
        };
        entry.file.bytes_done = bytes_done;
        entry.file.expected_size = expected.or(entry.file.expected_size);
        self.rates.note(file_id, bytes_done, Instant::now());
        if self.breath.is_none() {
            self.breath = Some(cx.spawn(async move |queue, cx| {
                cx.background_executor().timer(BREATH).await;
                queue
                    .update(cx, |queue, cx| {
                        queue.breath = None;
                        queue.tell(cx);
                    })
                    .ok();
            }));
        }
        self.settle = Some(cx.spawn(async move |queue, cx| {
            cx.background_executor().timer(SETTLED).await;
            queue.update(cx, |queue, cx| queue.tell(cx)).ok();
        }));
    }

    fn tell(&mut self, cx: &mut Context<Self>) {
        self.measure(cx);
        cx.emit(QueueNews::Progress);
    }

    /// Le lot un pas plus loin, et l'anneau de la colonne avec lui.
    fn measure(&mut self, cx: &mut Context<Self>) {
        let (lot, progress) = step(self.lot.as_ref(), self.entries.iter(), &self.rates, Instant::now());
        match (&self.lot, &lot) {
            // Plus rien en route : ce qui en est arrivé entier s'annonce.
            (Some(before), None) => {
                self.arrived = (self.entries.iter())
                    .filter(|entry| entry.file.status == OfflineStatus::Complete)
                    .map(|entry| entry.file.id)
                    .filter(|id| before.members.contains(&(*id as f64)))
                    .collect();
            }
            (_, Some(_)) => self.arrived.clear(),
            _ => {}
        }
        (self.lot, self.progress) = (lot, progress);
        // Le débit du lot se mesure sur ce qu'il reçoit en tout : il ne tombe pas de moitié à chaque titre qui
        // commence, le temps que le sien soit connu.
        if let Some(lot) = self.progress {
            self.rates.note(LOT, lot.bytes_done as i64, Instant::now());
        }
        // Au centième : la colonne ne se redessine que pour un pour cent de plus.
        let ring = self
            .progress
            .map(|lot| (lot.ratio.unwrap_or(0.0) * 100.0).floor() as f32 / 100.0);
        bar::set_queue(cx, ring);
    }
}

#[cfg(test)]
pub(crate) mod tests;
