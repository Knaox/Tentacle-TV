//! LE CARNET SUIT LE MOTEUR HORS LIGNE : relu à chaque changement (un titre gardé, arrivé, retiré ; un autre compte), avancé à
//! chaque lot d'octets sans rien relire. Une relecture à la fois ; à vingt titres de front, les octets se disent ensemble.

use std::collections::HashMap;

use super::KeptBook;
use super::marks::address_of;
use crate::connectivity::{ConnectivityEvent, offline_now};
use crate::context::CoreContext;
use crate::door::Event;
use crate::freshness::FreshnessEvent;
use crate::octave::door::offline_pages;
use crate::offline::OfflineEvent;
use crate::offline::engine::paths::{media_file_exists, safe_join};
use crate::offline::intents::music::{OfflineMusicAnswer, OfflineMusicIntent, OfflineMusicKept};
use crate::offline::intents::music_handle;
use crate::offline::local_server::file_url;
use crate::offline::rules::connectivity::OfflineConnectivityState;
use crate::offline::runtime::local::with_base;

/// Deux fois et demie par seconde : une barre qui avance, pas une page qui se refait sans cesse.
const REST_MS: u64 = 400;

#[derive(Default)]
struct Watch {
    /// Le réseau, d'après la dernière annonce.
    online: Option<bool>,
    reading: bool,
    /// Un changement est arrivé pendant la relecture : elle recommence.
    again: bool,
    /// Les octets arrivés depuis la dernière annonce, par fichier.
    arrived: HashMap<i64, (i64, Option<i64>)>,
    resting: bool,
}

pub(super) fn listen(context: &CoreContext) {
    if context.with_state(|book: &mut KeptBook| std::mem::replace(&mut book.listening, true)) {
        return;
    }
    let online = !offline_now(context);
    context.with_state(|watch: &mut Watch| watch.online = Some(online));
    let listener = context.clone();
    context.events.subscribe_typed(move |event| match event {
        // Un autre compte, un profil ouvert ou quitté : ce qu'il garde n'est pas ce que gardait l'autre.
        Event::Offline(OfflineEvent::Changed) | Event::Freshness(FreshnessEvent::Everything { .. }) => {
            let task = listener.clone();
            listener.tasks.spawn(async move { reread(&task).await });
        }
        // Le réseau revient : les pages des playlists gardées se relisent, qu'un écran les montre ou non.
        Event::Connectivity(ConnectivityEvent::Changed { view }) => {
            let online = view.state == OfflineConnectivityState::Online;
            let was = listener.with_state(|watch: &mut Watch| watch.online.replace(online));
            if online && was == Some(false) {
                offline_pages::refresh(&listener);
            }
        }
        Event::Offline(OfflineEvent::Progress {
            file_id,
            bytes_done,
            expected_size,
        }) => {
            let rest = listener.with_state(|watch: &mut Watch| {
                watch.arrived.insert(*file_id, (*bytes_done, *expected_size));
                std::mem::replace(&mut watch.resting, true)
            });
            if !rest {
                advance_and_rest(&listener);
            }
        }
        _ => {}
    });
}

/// La première avancée se montre tout de suite, les suivantes ensemble.
fn advance_and_rest(context: &CoreContext) {
    let task = context.clone();
    context.tasks.spawn(async move {
        loop {
            let news = task.with_state(|watch: &mut Watch| {
                let news = std::mem::take(&mut watch.arrived);
                watch.resting = !news.is_empty();
                news
            });
            if news.is_empty() {
                return;
            }
            if advance(&task, &news) {
                super::tell(&task);
            }
            task.timers.wait(REST_MS).await;
        }
    });
}

fn advance(context: &CoreContext, news: &HashMap<i64, (i64, Option<i64>)>) -> bool {
    let now_ms = context.host.clock.monotonic_ms();
    context.with_state(|book: &mut KeptBook| {
        let mut received = 0;
        let mut moved = false;
        for copy in &mut book.tracks {
            // Fini depuis : la liste relue a raison, un octet annoncé plus tôt ne le remet pas en route.
            let over = matches!(copy.status.as_str(), "complete" | "canceled");
            let Some((bytes, expected)) = news.get(&copy.file_id).filter(|_| !over) else {
                continue;
            };
            received += (bytes - copy.bytes_done).max(0);
            copy.bytes_done = *bytes;
            copy.expected_size = expected.or(copy.expected_size);
            // Des octets arrivent : la préparation est finie.
            copy.status = "downloading".to_owned();
            copy.preparing = Some(false);
            moved = true;
        }
        book.pace.received(received, now_ms);
        moved
    })
}

/// Relit ce que le compte de l'appareil garde ; rend quand c'est dit.
pub(super) async fn reread(context: &CoreContext) {
    let busy = context.with_state(|watch: &mut Watch| {
        watch.again |= watch.reading;
        std::mem::replace(&mut watch.reading, true)
    });
    if busy {
        return;
    }
    loop {
        if let Ok(OfflineMusicAnswer::MusicList(kept)) =
            music_handle::handle(context, OfflineMusicIntent::MusicList).await
        {
            take(context, kept);
            super::tell(context);
        }
        let again = context.with_state(|watch: &mut Watch| {
            watch.reading = watch.again;
            std::mem::take(&mut watch.again)
        });
        if !again {
            return;
        }
    }
}

fn take(context: &CoreContext, kept: OfflineMusicKept) {
    let mut tracks: Vec<_> = kept.tracks.into_iter().map(|track| track.track).collect();
    let unknown: Vec<String> = context.read_state(|book: &KeptBook| {
        let rels = tracks.iter().filter_map(|copy| copy.cover_rel.clone());
        rels.filter(|rel| !book.covers.contains_key(rel)).collect()
    });
    let found = on_disk(context, unknown);
    let now_ms = context.host.clock.monotonic_ms();
    context.with_state(|book: &mut KeptBook| {
        let before: HashMap<i64, (i64, bool)> = book
            .tracks
            .iter()
            .map(|copy| (copy.file_id, (copy.bytes_done, copy.status == "downloading")))
            .collect();
        let mut received = 0;
        for copy in &mut tracks {
            let Some((seen, was_running)) = before.get(&copy.file_id).copied() else {
                continue;
            };
            received += (copy.bytes_done - seen).max(0);
            // La base n'écrit ses octets que de temps en temps : une ligne relue ne recule pas.
            if was_running && copy.status == "downloading" {
                copy.bytes_done = copy.bytes_done.max(seen);
            }
        }
        book.covers.extend(found);
        for copy in &tracks {
            if !book.addresses.contains_key(&copy.file_id)
                && let Some(address) = address_of(copy)
            {
                book.addresses.insert(copy.file_id, address);
            }
        }
        book.loaded = true;
        book.tracks = tracks;
        book.collections = kept.collections;
        book.reindex();
        book.pace.received(received, now_ms);
        book.pace.running(book.tracks.as_slice(), now_ms);
    });
}

/// Les pochettes qui sont vraiment sur le disque, et leur adresse.
fn on_disk(context: &CoreContext, rels: Vec<String>) -> Vec<(String, String)> {
    if rels.is_empty() {
        return Vec::new();
    }
    let Ok(volume) = with_base(context, |opened| Ok(opened.volume.clone())) else {
        return Vec::new();
    };
    let address = |rel: String| {
        let there = media_file_exists(&volume, &rel);
        let path = there.then(|| safe_join(&volume, &rel).ok()).flatten()?;
        Some((rel, file_url(&path)))
    };
    rels.into_iter().filter_map(address).collect()
}
