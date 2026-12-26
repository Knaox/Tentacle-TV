//! D'AVANCE : ce qu'une lecture demande au serveur avant d'ouvrir son flux — le titre, la réponse de lecture — part dès
//! qu'on VISE « Lire » (le pointeur s'y pose, le doigt appuie, la carte « À suivre » paraît). L'ouverture trouve la
//! réponse là, ou en route : ces allers-retours ne s'attendent plus.
//!
//! Ce que cela coûte à qui ne lit pas : trois à quatre demandes légères ; une fois par lien, tant qu'on n'en sait rien,
//! la mesure de son débit. JAMAIS un rapport de lecture, ni une conversion : Jellyfin n'en lance une qu'à la première
//! demande du flux. Quelques kilo-octets sont gardés, pour un seul titre, et ne servent qu'une fois.

use std::cell::RefCell;
use std::rc::Rc;

use super::choice::EngineSeat;
use super::kept::kept_source;
use super::link;
use super::load::image_subtitle;
use super::negotiate::{OpenRequest, open};
use super::opening::{asked_start, load_item, opening_tracks};
use super::quality::{AutoCap, Tier, cap_for};
use super::setup::{PlayerSetup, PlayerTarget};
use super::state::PlayerSessions;
use crate::context::CoreContext;
use crate::host::sync::{SlotReceiver, SlotSender, slot};
use crate::playback::open::PlaybackOpening;
use crate::playback::plan::prime_bitrate;
use crate::playback::watch::{WatchItem, WatchKind, watch_kind};

/// Une réponse plus vieille ne sert plus : la reprise a pu changer ailleurs.
const KEEP_MS: u64 = 45_000;
/// Viser encore aussitôt ne redemande rien ; au-delà, une piste a pu être choisie entre-temps.
const SAME_AIM_MS: u64 = 4_000;

/// Le terrain préparé d'une lecture.
pub(super) struct Groundwork {
    pub watch: Rc<WatchItem>,
    pub cap: Option<AutoCap>,
    /// Ce qui a été demandé : l'ouverture ne s'en sert que si elle demanderait la même chose.
    pub request: OpenRequest,
    pub opening: PlaybackOpening,
    pub engine: EngineSeat,
}

/// Un résultat que plusieurs attendent : le titre d'abord, le terrain ensuite.
struct Awaited<T> {
    value: Option<Option<Rc<T>>>,
    waiting: Vec<SlotSender<Option<Rc<T>>>>,
}

/// Une valeur attendue par plusieurs, dite une fois.
pub(super) struct Shared<T>(Rc<RefCell<Awaited<T>>>);

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Shared<T> {
    fn new() -> Self {
        Self(Rc::new(RefCell::new(Awaited {
            value: None,
            waiting: Vec::new(),
        })))
    }

    fn settle(&self, value: Option<Rc<T>>) {
        let waiting = {
            let mut state = self.0.borrow_mut();
            if state.value.is_some() {
                return;
            }
            state.value = Some(value.clone());
            std::mem::take(&mut state.waiting)
        };
        for waiter in waiting {
            waiter.fill(value.clone());
        }
    }

    pub async fn wait(&self) -> Option<Rc<T>> {
        let receiver: SlotReceiver<Option<Rc<T>>> = {
            let mut state = self.0.borrow_mut();
            if let Some(value) = &state.value {
                return value.clone();
            }
            let (sender, receiver) = slot();
            state.waiting.push(sender);
            receiver
        };
        receiver.await.flatten()
    }
}

/// Un titre visé.
pub(super) struct Ahead {
    target: PlayerTarget,
    born: u64,
    item: Shared<WatchItem>,
    ground: Shared<Groundwork>,
}

/// Prépare la lecture de ce titre. Rend le titre dès qu'il est là ; `None` : gardé sur l'appareil, sans flux, ou
/// illisible.
pub(super) async fn aim(context: &CoreContext, target: PlayerTarget, setup: PlayerSetup) -> Option<Rc<WatchItem>> {
    let now = context.host.clock.monotonic_ms();
    let known = context.read_state(|sessions: &PlayerSessions| {
        let ahead = sessions.ahead.as_ref()?;
        let same = ahead.target == target && now.saturating_sub(ahead.born) < SAME_AIM_MS;
        same.then(|| ahead.item.clone())
    });
    if let Some(item) = known {
        return item.wait().await;
    }
    let (item, ground) = (Shared::new(), Shared::new());
    let ahead = Ahead {
        target: target.clone(),
        born: now,
        item: item.clone(),
        ground: ground.clone(),
    };
    context.with_state(|sessions: &mut PlayerSessions| sessions.ahead = Some(ahead));
    let (task, told) = (context.clone(), item.clone());
    context.tasks.spawn(async move {
        let work = prepare(&task, &target, &setup, &told).await;
        told.settle(None);
        ground.settle(work.map(Rc::new));
    });
    // Pas lue : elle se rend d'elle-même.
    let task = context.clone();
    context.timers.after(KEEP_MS, move || {
        task.with_state(|sessions: &mut PlayerSessions| {
            if sessions.ahead.as_ref().is_some_and(|ahead| ahead.born == now) {
                sessions.ahead = None;
            }
        });
    });
    item.wait().await
}

/// Prend ce qui a été préparé pour cette lecture ; rien si l'on visait autre chose, ou il y a trop longtemps.
pub(super) fn claim(context: &CoreContext, target: &PlayerTarget) -> Option<Shared<Groundwork>> {
    let now = context.host.clock.monotonic_ms();
    let ahead = context.with_state(|sessions: &mut PlayerSessions| sessions.ahead.take())?;
    (ahead.target == *target && now.saturating_sub(ahead.born) < KEEP_MS).then_some(ahead.ground)
}

/// Les demandes de l'ouverture (`opening`, puis `negotiate`), sans rien ouvrir.
async fn prepare(
    context: &CoreContext,
    target: &PlayerTarget,
    setup: &PlayerSetup,
    item: &Shared<WatchItem>,
) -> Option<Groundwork> {
    // Un titre gardé se lit sur l'appareil : rien à demander.
    if kept_source(context, &target.item_id).await.is_some() {
        return None;
    }
    let known = link::known(context).await;
    if known.is_none() {
        prime_bitrate(context);
    }
    let watch = Rc::new(load_item(context, &target.item_id).await.ok()?);
    if watch_kind(&watch.item) != WatchKind::Playable {
        return None;
    }
    item.settle(Some(watch.clone()));
    let mut engine = EngineSeat::of(setup.device);
    engine.decide(context, &watch, target.version.as_deref()).await;
    let (audio, subtitle) = opening_tracks(&watch);
    let start = asked_start(target.start_seconds, watch.runtime_seconds).or(watch.resume_seconds);
    let cap = cap_for(known, &watch.item);
    let request = OpenRequest {
        item_id: watch.item_id.clone(),
        version: target.version.clone().or_else(|| watch.media_source_id.clone()),
        audio,
        subtitle,
        image: image_subtitle(&watch, subtitle),
        start: start.unwrap_or(0.0),
        tier: cap.and_then(|cap| Tier::of(&cap.preset)),
        engine: engine.chosen(),
        convert: false,
    };
    let opening = open(context, setup.device, &watch, &request, engine.rights)
        .await
        .ok()?;
    Some(Groundwork {
        watch,
        cap,
        request,
        opening,
        engine,
    })
}
