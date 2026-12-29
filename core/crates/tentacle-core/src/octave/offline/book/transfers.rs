//! LA FILE des titres qui partent sur l'appareil — la carte en tête de « Sur cet appareil », l'entrée des réglages.
//!
//! Le débit se mesure sur ce que TOUTE la file reçoit : un titre de musique arrive trop vite pour que le sien se mesure.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::KeptBook;
use super::lot::{lot_of, moving, wanted_pause};
use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::door::OctaveEvent;
use crate::octave::offline::kept::{KeptMusicTrack, track_fraction, track_stage};
use crate::octave::offline::kept_track::kept_to_track;
use crate::octave::offline::rules::{ready_in_words, server_pacing_of};
use crate::offline::shelf::rates::Rates;
use crate::text::measure::{DurationStyle, duration_text, rate_text, size_text};

/// Sans un octet de plus pendant ce temps, alors que des titres sont en route : bloqué.
const STALL_MS: u64 = 20_000;
/// Au repos, rien n'arriverait redessiner la carte : le blocage se relit à ce pas, tant que la file se regarde et roule.
const BEAT_MS: u64 = 5_000;
/// La file dépliée s'arrête là ; le compte reste dit.
const ROWS: usize = 60;
/// La clé de la file entière parmi les débits.
const ALL: i64 = -1;

/// Ce que la file a reçu, et quand.
#[derive(Default)]
pub(super) struct Pace {
    rates: Rates,
    received: i64,
    moved_at: u64,
    running: bool,
    /// Combien d'écrans regardent la file, dans quelle langue, et ce qu'ils savent.
    readers: usize,
    lang: String,
    told: Option<KeptTransfers>,
    beating: bool,
}

impl Pace {
    pub(super) fn received(&mut self, bytes: i64, now_ms: u64) {
        if bytes > 0 {
            self.received += bytes;
            self.moved_at = now_ms;
            self.rates.note(ALL, self.received, now_ms);
        }
    }

    pub(super) fn running(&mut self, tracks: &[KeptMusicTrack], now_ms: u64) {
        let running = tracks.iter().any(moving);
        if running && !self.running {
            self.moved_at = now_ms;
        }
        self.running = running;
    }

    pub(super) fn watched(&self) -> bool {
        self.readers > 0
    }
}

/// Le geste d'une rangée : la mettre en pause, la reprendre, la réessayer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum KeptTransferGesture {
    Pause,
    Resume,
    Retry,
}

/// Une rangée de la file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct KeptTransferRow {
    pub file_id: i64,
    pub title: String,
    pub artist: Option<String>,
    /// « paused » (voulue), « waiting », « preparing », « transferring » ou « failed ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub stage: crate::wire::FixedStr,
    pub percent: i64,
    pub gesture: KeptTransferGesture,
    /// Sa pochette : sur l'appareil si elle y est, sinon celle du serveur.
    pub artwork_url: Option<String>,
}

/// La file, prête à dessiner.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct KeptTransfers {
    /// Quelque chose est en route, en pause ou en défaut : sinon rien ne se montre.
    pub active: bool,
    /// Titres du lot arrivés, sur `total`.
    pub done: i64,
    pub total: i64,
    pub running: i64,
    pub paused_by_user: i64,
    pub failed: i64,
    /// De 0 à 1 : les octets quand on les connaît, sinon les titres.
    pub fraction: f64,
    /// Ce qui est arrivé et la taille du lot, écrits ; `null` : aucune taille connue.
    pub received_text: Option<String>,
    pub size_text: Option<String>,
    /// Une taille au moins est estimée.
    pub estimated: bool,
    /// Le temps restant et le débit, écrits ; `null` : pas encore mesurés.
    pub left_text: Option<String>,
    pub rate_text: Option<String>,
    /// Plus rien n'arrive depuis un moment.
    pub stalled: bool,
    /// Ce n'est pas une coupure : le serveur prépare les titres à son rythme, et peut avoir dit quand (`musicOffline:` + clé).
    pub server_pacing: bool,
    pub ready_key: Option<String>,
    pub ready_count: i64,
    pub can_pause: bool,
    pub can_resume: bool,
    /// Combien de titres dans la file ; `rows` en porte les premiers.
    pub queued: i64,
    pub rows: Vec<KeptTransferRow>,
}

#[allow(clippy::cast_possible_truncation)]
fn row(book: &KeptBook, copy: &KeptMusicTrack) -> KeptTransferRow {
    let stage = if wanted_pause(copy) {
        "paused"
    } else {
        track_stage(Some(copy))
    };
    KeptTransferRow {
        file_id: copy.file_id,
        title: copy.title.clone(),
        artist: copy.artist.clone().filter(|artist| !artist.is_empty()),
        stage,
        percent: (track_fraction(copy) * 100.0).floor() as i64,
        gesture: match copy.status.as_str() {
            "error" => KeptTransferGesture::Retry,
            "paused" => KeptTransferGesture::Resume,
            _ => KeptTransferGesture::Pause,
        },
        artwork_url: kept_to_track(copy, book.cover_of(copy))
            .text("artworkUrl")
            .map(str::to_owned),
    }
}

fn view(book: &KeptBook, now_ms: u64, wall_ms: i64) -> KeptTransfers {
    let Some(lot) = lot_of(&book.tracks) else {
        return KeptTransfers::default();
    };
    let lang = book.pace.lang.as_str();
    let count = |test: &dyn Fn(&KeptMusicTrack) -> bool| lot.queue.iter().filter(|copy| test(copy)).count() as i64;
    let running = count(&moving);
    let rate = book.pace.rates.of(ALL, now_ms).filter(|_| running > 0);
    let left = rate.filter(|_| lot.bytes_total.is_some());
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    let ready = server_pacing_of(Some(&book.tracks), wall_ms as f64)
        .ready_in_ms
        .and_then(|ms| ms.as_f64())
        .filter(|_| lot.server_pacing)
        .map(ready_in_words);
    #[allow(clippy::cast_possible_truncation)]
    KeptTransfers {
        active: true,
        done: lot.done as i64,
        total: lot.total as i64,
        running,
        paused_by_user: count(&wanted_pause),
        failed: count(&|copy| copy.status == "error"),
        fraction: lot.fraction,
        received_text: lot.bytes_total.map(|_| size_text(lot.bytes_done, lang)),
        size_text: lot.bytes_total.map(|total| size_text(total as i64, lang)),
        estimated: lot.estimated,
        left_text: left
            .map(|rate| lot.remaining / rate * 1_000.0)
            .filter(|ms| *ms > 0.0)
            .and_then(|ms| duration_text(ms, lang, DurationStyle::Wait)),
        rate_text: rate_text(rate, lang),
        stalled: running > 0 && now_ms.saturating_sub(book.pace.moved_at) >= STALL_MS,
        server_pacing: lot.server_pacing,
        ready_key: ready.map(|(key, _)| key.to_owned()),
        ready_count: ready.map_or(0, |(_, count)| count),
        can_pause: lot
            .queue
            .iter()
            .any(|copy| matches!(copy.status.as_str(), "queued" | "downloading")),
        can_resume: lot.queue.iter().any(|copy| wanted_pause(copy)),
        queued: lot.queue.len() as i64,
        rows: lot.queue.iter().take(ROWS).map(|copy| row(book, copy)).collect(),
    }
}

/// Un écran regarde la file, dans sa langue.
pub fn watch(context: &CoreContext, lang: &str) -> KeptTransfers {
    let (now_ms, wall_ms) = (context.host.clock.monotonic_ms(), context.now_ms());
    let told = context.with_state(|book: &mut KeptBook| {
        book.pace.readers += 1;
        lang.clone_into(&mut book.pace.lang);
        let told = view(book, now_ms, wall_ms);
        book.pace.told = Some(told.clone());
        told
    });
    beat(context);
    told
}

pub fn unwatch(context: &CoreContext) {
    context.with_state(|book: &mut KeptBook| book.pace.readers = book.pace.readers.saturating_sub(1));
}

/// Redit la file si elle a changé.
pub(super) fn tell(context: &CoreContext) {
    let (now_ms, wall_ms) = (context.host.clock.monotonic_ms(), context.now_ms());
    let news = context.with_state(|book: &mut KeptBook| {
        let now = view(book, now_ms, wall_ms);
        let changed = book.pace.told.as_ref() != Some(&now);
        book.pace.told = Some(now.clone());
        changed.then_some(now)
    });
    if let Some(transfers) = news {
        context
            .events
            .emit(&Event::Octave(OctaveEvent::KeptTransfers { transfers }));
    }
    beat(context);
}

/// Tant que la file se regarde et roule, elle se relit même si rien n'arrive. Au repos, aucun minuteur.
fn beat(context: &CoreContext) {
    let needed = |book: &KeptBook| book.pace.watched() && book.pace.running;
    let start =
        context.with_state(|book: &mut KeptBook| needed(book) && !std::mem::replace(&mut book.pace.beating, true));
    if !start {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        task.timers.wait(BEAT_MS).await;
        let go = task.with_state(|book: &mut KeptBook| {
            book.pace.beating = false;
            needed(book)
        });
        if go {
            tell(&task);
        }
    });
}

/// Les titres que vise un geste sur TOUTE la file : jamais les films, qu'elle ne montre pas.
pub fn aimed(book: &KeptBook, gesture: KeptTransferGesture) -> Vec<i64> {
    let aims = |copy: &&KeptMusicTrack| match gesture {
        KeptTransferGesture::Pause => matches!(copy.status.as_str(), "queued" | "downloading"),
        KeptTransferGesture::Resume => wanted_pause(copy),
        KeptTransferGesture::Retry => copy.status == "error",
    };
    book.tracks.iter().filter(aims).map(|copy| copy.file_id).collect()
}

#[cfg(test)]
#[path = "transfers_tests.rs"]
mod tests;
