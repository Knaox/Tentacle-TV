//! Ce que le suivi d'un lot DIT au natif (suite de `follow.rs`) : le dessin quand il a changé, l'annonce de ce qui est prêt.

use super::device::behind;
use super::follow::{OfflineFollowSetup, OfflineLiveFate};
use crate::context::CoreContext;
use crate::door::Event;
use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::events::OfflineEvent;
use crate::offline::shelf::follow::{OfflineFollowCard, OfflineNotice, disk_full_notice, ready_notice};
use crate::offline::state::OfflineState;

/// Un dessin refusé se retente devant, au plus à ce rythme.
const RETRY_EVERY_MS: i64 = 10_000;
/// La notification simple d'Android, suivi coupé : au plus un pour-cent toutes les deux secondes.
const PLAIN_EVERY_MS: i64 = 2_000;

/// Tout ce qui est en route, musique comprise, et sa part reçue ; `None` tant qu'aucune taille n'est connue.
pub(super) fn in_the_air(context: &CoreContext) -> (i64, Option<i64>) {
    context.read_state(|state: &OfflineState| {
        let pending = (state.opened.as_ref()).and_then(|opened| opened.engine.pending().ok());
        let sized = state.follow.flown.values().filter(|(_, size)| *size > 0);
        let (done, size) = sized.fold((0, 0), |(done, all), (bytes, size)| {
            (done + bytes.min(size), all + size)
        });
        let percent = (size > 0).then(|| (done.saturating_mul(100) + size / 2) / size);
        (pending.unwrap_or(1), percent)
    })
}

/// « Prêt à regarder hors ligne », « Espace insuffisant », et le moment de demander la permission.
pub(super) fn announce(context: &CoreContext, setup: &OfflineFollowSetup, entries: &[OfflineListEntry], seen: bool) {
    let step = context.with_state(|state: &mut OfflineState| state.follow.arrivals.step(entries));
    let of = |ids: &[i64]| -> Vec<OfflineListEntry> {
        let named = entries.iter().filter(|entry| ids.contains(&entry.file.id));
        named.cloned().collect()
    };
    let mut said = Vec::new();
    // Le suivi en direct est lui aussi une notification, sur Android.
    if step.started && (setup.notify_ready || setup.live) {
        said.push(OfflineNotice::AskPermission);
    }
    if setup.notify_ready && seen {
        said.extend((of(&step.disk_full).iter()).map(|entry| disk_full_notice(entry, &setup.words)));
        said.extend(ready_notice(&of(&step.ready), &setup.words, &setup.lang));
    }
    for notice in said {
        context.events.emit(&Event::Offline(OfflineEvent::Notice { notice }));
    }
}

/// Dit au système ce qui a changé, et rien d'autre. `must` : le moteur a décidé de redessiner.
pub(super) fn publish(context: &CoreContext, next: Option<OfflineFollowCard>, must: bool, plain: bool) {
    let (now_ms, away) = (context.now_ms(), behind(context));
    let drawing = context.with_state(|state: &mut OfflineState| {
        let follow = &mut state.follow;
        let draws = match (&follow.shown, &next) {
            // Une activité laissée par un lancement d'avant (l'app tuée en plein transfert) s'en va aussi.
            (None, None) => follow.drawing == 0,
            (Some(_), None) | (None, Some(_)) => true,
            (Some(_), Some(_)) if follow.fate == Some(OfflineLiveFate::Dismissed) => false,
            (Some(shown), Some(next)) => {
                let since_ms = now_ms.saturating_sub(follow.drawn_ms);
                // « Prêt dans 12 min » se récrit quand la minute change.
                let rewritten = shown.status != next.status && (!plain || since_ms >= PLAIN_EVERY_MS);
                let refused = follow.fate == Some(OfflineLiveFate::Refused) && !away && since_ms >= RETRY_EVERY_MS;
                (must && !(plain && shown == next)) || rewritten || refused
            }
        };
        if !draws {
            return None;
        }
        follow.shown.clone_from(&next);
        follow.fate = None;
        follow.drawn_ms = now_ms;
        follow.drawing += 1;
        Some((follow.drawing, follow.keeps_app))
    });
    if let Some((drawing, held)) = drawing {
        let card = next.map(Box::new);
        let live = OfflineEvent::Live { drawing, held, card };
        context.events.emit(&Event::Offline(live));
    }
}
