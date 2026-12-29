//! TRENTE JOURS sans que le compte ait répondu : hors ligne, il ne se tient plus pour valide, et la page le dit
//! (`surface.expired`). L'app le redemandait chaque minute ; le moteur l'annonce à l'heure dite, et le regarde à nouveau
//! au retour devant : le système gèle les minuteries d'une app endormie.

use super::local::{stored, viewer, with_base};
use super::step::announce_changed;
use crate::context::CoreContext;
use crate::offline::engine::session;
use crate::offline::state::OfflineState;

/// Ce qui reste au compte de l'appareil, en millisecondes ; négatif : passé. `None` : jamais photographié, ou personne.
fn left_ms(context: &CoreContext) -> Option<i64> {
    let user_id = viewer(context).ok().flatten()?;
    let now_ms = context.now_ms();
    let photo = with_base(context, |opened| {
        stored(session::get(opened.engine.db(), &user_id, now_ms))
    });
    photo
        .ok()
        .flatten()
        .map(|photo| photo.expires_at.saturating_sub(now_ms))
}

pub(super) fn is_over(context: &CoreContext) -> bool {
    left_ms(context).is_some_and(|left| left < 0)
}

/// Une seule attente à la fois.
pub(super) fn watch(context: &CoreContext) {
    let left = left_ms(context);
    let task = left.and_then(|left| u64::try_from(left).ok()).map(|left| {
        let task = context.clone();
        context.tasks.spawn(async move {
            task.timers.wait(left.saturating_add(1)).await;
            if is_over(&task) {
                announce_changed(&task);
            }
        })
    });
    let previous = context.with_state(|state: &mut OfflineState| std::mem::replace(&mut state.local.expiry, task));
    if let Some(previous) = previous {
        previous.cancel();
    }
    if left.is_some_and(|left| left < 0) {
        announce_changed(context);
    }
}
