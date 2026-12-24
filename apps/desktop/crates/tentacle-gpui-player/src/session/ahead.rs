//! D'AVANCE : ce qu'une lecture demande au serveur avant d'ouvrir son flux — le titre, la réponse de lecture, les
//! pistes — part dès que le pointeur se POSE sur « Lire » (`route::aimed`), au plus tard à l'appui.
//! Le clic trouve la réponse là, ou en route : ces allers-retours ne s'attendent plus.
//!
//! Ce que cela coûte à qui ne lit pas : trois à quatre demandes légères ; une fois par lien (`link.rs`), tant qu'on
//! n'en sait rien, la mesure de son débit (3 Mo). JAMAIS un rapport de lecture, ni un transcodage : Jellyfin
//! n'en lance un qu'à la première demande du flux, qui reste au clic. Quelques kilo-octets sont gardés, pour un
//! seul titre, et ne servent qu'une fois.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use futures_util::FutureExt;
use futures_util::future::Shared;
use gpui::{App, AsyncApp, Task};
use tentacle_client::{Client, NativeOpenTracks, PlaybackOpening, PlaybackProfileRequest, PlaybackWatchItem};
use tentacle_gpui_kit::{arrival, engine, images, route};

use super::auto_quality::{AutoCap, cap_for, prime};
use super::detour::is_playable;
use super::engine::{OpenRequest, open, watch_item};
use super::group_start::asked_start;
use super::native_tracks::{image_subtitle, open_tracks};
use crate::stage::WatchTarget;

/// Une réponse plus vieille ne sert plus : la reprise a pu changer ailleurs.
const KEEP: Duration = Duration::from_secs(45);
/// Le pointeur qui revient aussitôt ne redemande rien ; au-delà, une piste a pu être choisie entre-temps.
const SAME_AIM: Duration = Duration::from_secs(4);

/// Le terrain préparé d'une lecture.
pub(super) struct Groundwork {
    pub watch: Rc<PlaybackWatchItem>,
    pub cap: Option<AutoCap>,
    /// Ce qui a été demandé : l'ouverture ne s'en sert que si elle demanderait la même chose.
    pub request: OpenRequest,
    pub opening: PlaybackOpening,
    pub tracks: Option<NativeOpenTracks>,
}

pub(super) type Work = Shared<Task<Option<Rc<Groundwork>>>>;

struct Ahead {
    target: WatchTarget,
    born: Instant,
    work: Work,
}

thread_local! {
    /// Un seul titre à la fois : le dernier visé.
    static AHEAD: RefCell<Option<Ahead>> = const { RefCell::new(None) };
}

pub(crate) fn install(cx: &mut App) {
    route::on_prepare(cx, "/watch/:itemId", |route, params, cx| {
        prepare(WatchTarget::of(route, params), cx);
    });
}

fn prepare(target: WatchTarget, cx: &mut App) {
    let known = AHEAD.with_borrow(|ahead| {
        ahead
            .as_ref()
            .is_some_and(|ahead| ahead.target == target && ahead.born.elapsed() < SAME_AIM)
    });
    if known || !engine::is_installed(cx) {
        return;
    }
    // La bibliothèque de mpv se charge du disque à la première lecture du lancement (60 à 80 ms) : pas pendant le clic.
    cx.background_executor()
        .spawn(async {
            let _ = crate::video::mpv::ffi::api();
        })
        .detach();
    let client = engine::client(cx);
    let wanted = target.clone();
    let work = cx.spawn(async move |cx| ask(&client, &wanted, cx).await).shared();
    let born = Instant::now();
    AHEAD.set(Some(Ahead { target, born, work }));
    // Pas lue : elle se rend d'elle-même.
    cx.spawn(async move |cx| {
        cx.background_executor().timer(KEEP).await;
        AHEAD.with_borrow_mut(|ahead| {
            if ahead.as_ref().is_some_and(|ahead| ahead.born == born) {
                *ahead = None;
            }
        });
    })
    .detach();
}

/// Le titre visé, si sa préparation est en route ou faite : qui veut en lire un mot n'en redemande rien.
pub(crate) fn underway(item_id: &str) -> Option<impl Future<Output = Option<Rc<PlaybackWatchItem>>> + use<>> {
    let work = AHEAD.with_borrow(|ahead| {
        let ahead = ahead.as_ref()?;
        (ahead.target.item_id == item_id).then(|| ahead.work.clone())
    })?;
    Some(async move { work.await.map(|work| work.watch.clone()) })
}

/// Prend ce qui a été préparé pour cette lecture ; rien si l'on visait autre chose, ou il y a trop longtemps.
pub(super) fn claim(item_id: &str, version: Option<&str>, start: Option<f64>) -> Option<Work> {
    AHEAD.take().and_then(|ahead| {
        let same = ahead.target.item_id == item_id
            && ahead.target.version.as_deref() == version
            && ahead.target.start == start;
        (same && ahead.born.elapsed() < KEEP).then_some(ahead.work)
    })
}

/// Les demandes de l'ouverture (`WatchSession::open`, puis `reopen`), sans rien ouvrir.
async fn ask(client: &Client, target: &WatchTarget, cx: &AsyncApp) -> Option<Rc<Groundwork>> {
    // Un titre gardé se lit sur le disque : rien à demander.
    if super::local::local_source(client, &target.item_id, cx).await.is_some() {
        return None;
    }
    let known = cx.update(|cx| super::link::known(cx));
    if known.is_none() {
        prime(client).await;
    }
    let watch = Rc::new(watch_item(client, &target.item_id).await.ok()?);
    if !is_playable(&watch) {
        return None;
    }
    // L'image de son attente, avec : d'un épisode au suivant, aucune page ne l'a encore montrée (sa fiche, si : `address_of`).
    if let Some(url) = watch
        .poster_url
        .clone()
        .filter(|_| arrival::address_of(&watch.item_id).is_none())
    {
        cx.update(|cx| images::fetch_ahead(url, cx));
    }
    let start = asked_start(target.start, watch.runtime_seconds)
        .or(watch.resume_seconds)
        .unwrap_or(0.0);
    let audio = watch.default_audio_index;
    let subtitle = watch.default_subtitle_index.filter(|index| *index >= 0.0);
    let cap = cap_for(client, known, &watch.item).await;
    let request = OpenRequest {
        item_id: watch.item_id.clone(),
        media_source_id: target.version.clone().or_else(|| watch.media_source_id.clone()),
        audio_index: audio,
        subtitle_index: image_subtitle(&watch, subtitle),
        start_seconds: start,
        tier: cap.and_then(|cap| cap.preset.bitrate.map(|bitrate| (bitrate, cap.preset.height))),
    };
    let opening = open(client, PlaybackProfileRequest::Mpv, &request).await.ok()?.ok()?;
    let tracks = open_tracks(client, &watch, opening.is_direct_play, audio, subtitle).await;
    Some(Rc::new(Groundwork {
        watch,
        cap,
        request,
        opening,
        tracks,
    }))
}
