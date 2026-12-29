//! LE SUIVI D'UN LOT HORS DE L'APP, mené par le moteur seul : la Live Activity d'iOS, la notification d'Android, l'annonce
//! « Prêt à regarder hors ligne ». JavaScript donne les mots et les deux réglages (`offline.followTransfers`), puis peut
//! dormir : chaque nouvelle de la file se redessine d'ici, par l'évènement `offline/live`, que le natif affiche tel quel.
//!
//! Le système a le dernier mot sur un dessin (`offline.liveFate`) : balayé par la personne, il ne revient qu'au prochain
//! lot ; refusé (iOS ne laisse démarrer une activité que l'app devant), il se retente devant. Un ordinateur ne dit rien
//! de lui : il n'a pas de suivi.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::device::behind;
use super::follow_tell::{announce, in_the_air, publish};
use super::local::viewer;
use crate::context::CoreContext;
use crate::offline::intents::engine_handle::kept_by_owner;
use crate::offline::rules::connectivity::OfflineSystem;
use crate::offline::shelf::follow::{OfflineFollowCard, OfflineFollowWords, card, plain_card};
use crate::offline::shelf::live_publish::OfflineLiveStep;
use crate::offline::shelf::ready_batch::ReadyBatch;
use crate::offline::shelf::watch;
use crate::offline::state::OfflineState;

/// Vingt nouvelles de suite se lisent en une fois ; app derrière, sans repos : l'attente pourrait s'endormir avec elle.
const REST_MS: u64 = 500;
/// Des octets qui arrivent : au plus un regard par seconde.
const PROGRESS_EVERY_MS: u64 = 1_000;

/// Ce que l'app donne une fois, et redonne quand la langue ou un réglage change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineFollowSetup {
    pub lang: String,
    pub words: OfflineFollowWords,
    /// « Suivi en direct ».
    pub live: bool,
    /// « Me prévenir quand un titre est prêt ».
    pub notify_ready: bool,
}

/// Ce que le système a fait d'un dessin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineLiveFate {
    Shown,
    /// Balayé par la personne : elle n'en veut pas, ce lot-ci.
    Dismissed,
    /// Refusé pour l'instant.
    Refused,
    /// Coupé dans les réglages du téléphone, ou un système qui ne sait pas.
    Unavailable,
}

#[derive(Default)]
pub struct FollowState {
    pub(super) setup: Option<OfflineFollowSetup>,
    /// À qui est la file qu'on suit.
    owner: Option<String>,
    pub(super) arrivals: ReadyBatch,
    /// Quelque chose tient l'app (un transfert, une relance) : Android a son service, et sa notification.
    pub(super) keeps_app: bool,
    /// Ce qui a volé depuis qu'elle est tenue, musique comprise : les octets reçus, sur ceux qu'on attend.
    pub(super) flown: HashMap<i64, (i64, i64)>,
    pub(super) shown: Option<OfflineFollowCard>,
    /// Le numéro du dernier dessin : seul SON sort compte. Zéro : rien n'a encore été dit au système.
    pub(super) drawing: i64,
    pub(super) fate: Option<OfflineLiveFate>,
    pub(super) drawn_ms: i64,
    /// Une relecture court, une autre est due, elle doit redessiner.
    running: bool,
    due: bool,
    forced: bool,
    progressed_ms: Option<u64>,
}

/// Ce qui amène un regard sur la file.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    /// Des octets de plus.
    Progress,
    /// La file a bougé.
    Moved,
    /// Redessiner l'état du moment, même sans rien de neuf.
    Again,
}

/// Les mots, et les réglages. Le lot en route se redit aussitôt.
pub fn set_up(context: &CoreContext, setup: OfflineFollowSetup) {
    context.with_state(|state: &mut OfflineState| state.follow.setup = Some(setup));
    look(context, Look::Again);
}

/// La file a bougé.
pub(super) fn moved(context: &CoreContext) {
    soon(context, false);
}

/// À qui appartient la file a pu changer.
pub(super) fn owner_changed(context: &CoreContext) {
    soon(context, true);
}

/// Des octets de plus sur un transfert.
pub(super) fn progressed(context: &CoreContext, file_id: i64, bytes: i64, expected: Option<i64>) {
    let now_ms = context.host.clock.monotonic_ms();
    let due = context.with_state(|state: &mut OfflineState| {
        let follow = &mut state.follow;
        follow.flown.insert(file_id, (bytes, expected.unwrap_or(0)));
        let due = follow.setup.is_some()
            && (follow.progressed_ms).is_none_or(|at| now_ms.saturating_sub(at) >= PROGRESS_EVERY_MS);
        if due {
            follow.progressed_ms = Some(now_ms);
        }
        due
    });
    if due {
        look(context, Look::Progress);
    }
}

/// Ce qui tient l'app a changé : la notification d'Android est prête AVANT que son service démarre.
pub(super) fn held(context: &CoreContext, keeps_app: bool) {
    context.with_state(|state: &mut OfflineState| {
        state.follow.keeps_app = keeps_app;
        if !keeps_app {
            state.follow.flown.clear();
        }
    });
    look(context, Look::Moved);
}

/// L'app passe derrière, ou revient. Derrière, elle va s'endormir : l'état du moment se publie avant ; devant, ce qui
/// avait été refusé se repose.
pub(super) fn place_changed(context: &CoreContext, behind: bool) {
    let again = context.read_state(|state: &OfflineState| {
        let follow = &state.follow;
        let refused = matches!(
            follow.fate,
            Some(OfflineLiveFate::Refused | OfflineLiveFate::Unavailable)
        );
        follow.shown.is_some() && follow.fate != Some(OfflineLiveFate::Dismissed) && (behind || refused)
    });
    if again {
        look(context, Look::Again);
    }
}

/// Le sort d'un dessin ; celui d'un plus ancien qui répond tard s'ignore.
pub fn told_fate(context: &CoreContext, drawing: i64, fate: OfflineLiveFate) {
    context.with_state(|state: &mut OfflineState| {
        if state.follow.drawing == drawing {
            state.follow.fate = Some(fate);
        }
    });
}

/// Un regard, tout de suite, puis un seul pour tout ce qui suit de près.
fn soon(context: &CoreContext, forced: bool) {
    let start = context.with_state(|state: &mut OfflineState| {
        let follow = &mut state.follow;
        if follow.setup.is_none() {
            return false;
        }
        follow.due = true;
        follow.forced |= forced;
        !std::mem::replace(&mut follow.running, true)
    });
    if !start {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        loop {
            let next = task.with_state(|state: &mut OfflineState| {
                let follow = &mut state.follow;
                follow.running = std::mem::take(&mut follow.due);
                follow.running.then(|| std::mem::take(&mut follow.forced))
            });
            let Some(forced) = next else { return };
            look(&task, if forced { Look::Again } else { Look::Moved });
            if !behind(&task) {
                task.timers.wait(REST_MS).await;
            }
        }
    });
}

fn look(context: &CoreContext, why: Look) {
    let Some((setup, system, keeps_app)) = context.read_state(|state: &OfflineState| {
        let setup = state.follow.setup.clone()?;
        Some((setup, state.device.system()?, state.follow.keeps_app))
    }) else {
        return;
    };
    // Un profil ouvert : le lot du compte continue en coulisse, et ne se montre pas.
    let seen = viewer(context).ok().flatten().is_some();
    let kept = kept_by_owner(context).ok();
    let open = kept.is_some();
    let entries = kept.unwrap_or_default();
    follow_owner(context);
    if open && why != Look::Progress {
        announce(context, &setup, &entries, seen);
    }
    let shown = setup.live && seen;
    let step = watch::follow(context, entries.clone(), shown, why == Look::Again);
    #[allow(clippy::cast_precision_loss)]
    let now_ms = context.now_ms() as f64;
    let content = match &step {
        OfflineLiveStep::Draw { content } => Some(content),
        OfflineLiveStep::None { content } => content.as_ref(),
        OfflineLiveStep::End => None,
    };
    let drawn = matches!(step, OfflineLiveStep::Draw { .. });
    let live = content.map(|content| card(content, &entries, &setup.words, &setup.lang, now_ms));
    let plain = live.is_none();
    let next = live.or_else(|| {
        let service = keeps_app && system == OfflineSystem::Android;
        service.then(|| {
            let (count, percent) = in_the_air(context);
            plain_card(count, percent, &setup.words, &setup.lang)
        })
    });
    // Moteur pas encore ouvert : rien à effacer, une activité d'un lancement d'avant est peut-être encore la bonne.
    if open || next.is_some() || context.read_state(|state: &OfflineState| state.follow.shown.is_some()) {
        let must = drawn || (plain && why != Look::Progress);
        publish(context, next, must, plain);
    }
}

/// Un autre compte : ce qu'on suivait n'est plus à lui.
fn follow_owner(context: &CoreContext) {
    context.with_state(|state: &mut OfflineState| {
        let owner = (state.opened.as_ref()).and_then(|opened| opened.account().map(str::to_owned));
        if owner.is_some() && owner != state.follow.owner {
            state.follow.owner = owner;
            state.follow.arrivals = ReadyBatch::default();
            state.queue.forget_lot();
        }
    });
}
