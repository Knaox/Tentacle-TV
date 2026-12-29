//! Ce que le moteur RETIENT de la file d'un moment à l'autre : le débit de chaque transfert, le lot entier
//! et sa mémoire (il ne recule pas), le titre qui fait la scène.
//!
//! Le lot se suit même quand personne ne regarde : la page s'ouvre sur le bon nombre.

use super::live;
use super::live_publish::{OfflineLiveStep, Published};
use super::lot;
use super::outlook::{self, Outlook};
use super::rates::Rates;
use crate::context::CoreContext;
use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::rules::catalog::OfflineQueueLot;
use crate::offline::state::OfflineState;

/// La clé du lot entier parmi les débits (les titres comptent à partir de un).
const LOT: i64 = -1;

#[derive(Default)]
pub struct QueueWatch {
    rates: Rates,
    lot: Option<OfflineQueueLot>,
    leader: Option<i64>,
    /// Les octets déjà vus de chaque transfert : la base ne les écrit que de temps en temps.
    seen: Vec<(i64, i64)>,
    /// Le lot que suit l'écran verrouillé, et ce qui y est affiché.
    batch: Vec<i64>,
    published: Published,
}

/// La file, à cet instant.
pub struct QueueNow {
    pub outlook: Option<Outlook>,
    /// Les titres du lot, arrivés compris.
    pub members: Vec<f64>,
    /// Le débit de chaque transfert, quand il est mesuré.
    pub rates: Vec<(i64, f64)>,
}

/// Des octets de plus sur un transfert.
pub fn note(context: &CoreContext, file_id: i64, bytes: i64) {
    let now_ms = context.host.clock.monotonic_ms();
    context.with_state(|state: &mut OfflineState| {
        let queue = &mut state.queue;
        queue.rates.note(file_id, bytes, now_ms);
        match queue.seen.iter_mut().find(|(known, _)| *known == file_id) {
            Some((_, seen)) => *seen = bytes,
            None => queue.seen.push((file_id, bytes)),
        }
    });
}

/// La file d'après ces lignes ; celles-ci sont mises à l'heure de ce qu'on a déjà vu arriver.
pub fn read(context: &CoreContext, entries: &mut [OfflineListEntry]) -> QueueNow {
    let now_ms = context.host.clock.monotonic_ms();
    context.with_state(|state: &mut OfflineState| state.queue.read(entries, now_ms))
}

/// Le suivi en direct, un pas plus loin : que dessiner. `shown` : faux quand rien ne doit se montrer
/// (profil ouvert, réglage coupé) — le lot, lui, continue d'être compté.
pub fn follow(context: &CoreContext, mut entries: Vec<OfflineListEntry>, shown: bool, force: bool) -> OfflineLiveStep {
    let wait = crate::offline::runtime::device::gate(context).and_then(|gate| gate.waits);
    let now = read(context, &mut entries);
    #[allow(clippy::cast_precision_loss)]
    let wall_ms = context.now_ms() as f64;
    context.with_state(|state: &mut OfflineState| {
        let queue = &mut state.queue;
        queue.batch = live::batch(&queue.batch, &entries);
        let view = live::view(&entries, &queue.batch, &now.rates, wait);
        queue.published.step(view.as_ref().filter(|_| shown), wall_ms, force)
    })
}

impl QueueWatch {
    /// Un autre compte : son lot n'est pas celui d'avant.
    pub fn forget_lot(&mut self) {
        self.batch.clear();
    }

    fn read(&mut self, entries: &mut [OfflineListEntry], now_ms: u64) -> QueueNow {
        let running = |entry: &OfflineListEntry| entry.file.status == OfflineStatus::Downloading;
        for entry in entries.iter_mut().filter(|entry| running(entry)) {
            if let Some((_, seen)) = self.seen.iter().find(|(id, _)| *id == entry.file.id) {
                // La base n'écrit que de temps en temps : ce qu'on a vu passer fait foi, en arrière aussi.
                entry.file.bytes_done = *seen;
            }
        }
        let alive = |id: i64| entries.iter().any(|entry| entry.file.id == id && running(entry));
        self.seen.retain(|(id, _)| alive(*id));
        self.rates.keep(|id| id == LOT || alive(id));

        let (lot, progress) = lot::step(self.lot.as_ref(), entries.iter(), &self.rates, now_ms);
        // Le débit du lot se mesure sur ce qu'il reçoit en tout : il ne tombe pas de moitié à chaque titre
        // qui commence, le temps que le sien soit connu.
        #[allow(clippy::cast_possible_truncation)]
        if let Some(progress) = &progress {
            self.rates.note(LOT, progress.bytes_done as i64, now_ms);
        }
        self.lot = lot;
        let outlook = outlook::of(entries, progress.as_ref(), self.rates.of(LOT, now_ms), self.leader);
        self.leader = outlook.as_ref().map(|outlook| outlook.leader);
        QueueNow {
            outlook,
            members: self.lot.as_ref().map(|lot| lot.members.clone()).unwrap_or_default(),
            rates: entries
                .iter()
                .filter_map(|entry| Some((entry.file.id, self.rates.of(entry.file.id, now_ms)?)))
                .collect(),
        }
    }
}
