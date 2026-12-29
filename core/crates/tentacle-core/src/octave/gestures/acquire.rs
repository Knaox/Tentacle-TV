//! LE DROIT D'AJOUTER à la bibliothèque, et ce qu'il en reste aujourd'hui — `useAcquireRights.ts` et `acquireRules.ts` :
//! aimer un titre d'ailleurs, ou le mettre dans une playlist, l'y fait entrer. L'extension règle ce droit et le TIENT (ses
//! routes refusent) ; ici on le lit une fois pour tout Octave, on le décompte à chaque ajout, et on le relit à minuit
//! (l'heure du serveur, `resetsAt`), après un ajout et après un refus. Une extension d'avant, ou muette : tout permis.

use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::octave::extension::{MusicProvider, requests};
use crate::octave::rights::{MusicRights, read_music_rights};

use super::GestureRefusal;

/// Ce que vaut une lecture des droits.
const FRESH_MS: i64 = 60_000;

/// `mayOfferAcquire`, `quotaExhausted` : plus rien aujourd'hui, le geste se refuse sans attendre le serveur.
pub fn exhausted(rights: &MusicRights) -> bool {
    rights.acquire && rights.remaining_today.is_some_and(|left| left <= 0)
}

/// Le reste à DIRE après un ajout (`remainingToTell`) : quand on approche de la limite — un cinquième d'elle, au moins 2, au
/// plus 5. Rien sans limite, rien à zéro (le refus le dira).
pub fn left_to_tell(rights: &MusicRights) -> Option<i32> {
    let left = rights.remaining_today.filter(|left| *left > 0)?;
    if !rights.acquire || rights.daily_limit <= 0 {
        return None;
    }
    let threshold = (rights.daily_limit + 4).div_euclid(5).clamp(2, 5);
    (left <= threshold).then_some(left as i32)
}

/// Un ajout accepté : un de moins (`afterOneAcquired`).
fn after_one(mut rights: MusicRights) -> MusicRights {
    rights.remaining_today = rights.remaining_today.map(|left| (left - 1).max(0));
    rights
}

struct Known {
    plugin_id: String,
    rights: MusicRights,
    read_at: i64,
}

#[derive(Default)]
struct AcquireState(Option<Known>);

fn known(context: &CoreContext, provider: &MusicProvider) -> Option<MusicRights> {
    let now = context.now_ms();
    context.read_state(|state: &AcquireState| {
        let known = state.0.as_ref()?;
        let resets = known.rights.resets_at.as_ref().and_then(|at| at.as_f64());
        let fresh = (0..FRESH_MS).contains(&(now - known.read_at)) && resets.is_none_or(|at| (now as f64) < at);
        (fresh && known.plugin_id == provider.plugin_id).then(|| known.rights.clone())
    })
}

/// Un refus, un ajout, un autre compte : à relire.
pub(crate) fn forget(context: &CoreContext) {
    context.with_state(|state: &mut AcquireState| state.0 = None);
}

/// Les droits de ce compte (`fetchMusicRights`).
pub async fn rights(context: &CoreContext, provider: &MusicProvider) -> MusicRights {
    let Some(route) = provider.route("rights") else {
        return MusicRights::before();
    };
    if let Some(known) = known(context, provider) {
        return known;
    }
    let raw = requests::call(context, HttpMethod::Get, &route, &[], None).await.ok();
    let Some(rights) = raw.as_ref().and_then(read_music_rights) else {
        return MusicRights::before();
    };
    let read_at = context.now_ms();
    context.with_state(|state: &mut AcquireState| {
        state.0 = Some(Known {
            plugin_id: provider.plugin_id.clone(),
            rights: rights.clone(),
            read_at,
        });
    });
    rights
}

/// Un ajout vient d'être accepté : décompté tout de suite, et ce qu'il faut en dire.
pub async fn took_one(context: &CoreContext, provider: &MusicProvider) -> Option<i32> {
    let next = after_one(rights(context, provider).await);
    let left = left_to_tell(&next);
    context.with_state(|state: &mut AcquireState| {
        if let Some(known) = &mut state.0 {
            known.rights = next;
        }
    });
    left
}

/// Le refus à dire ; la limite du jour dit son nombre.
pub async fn refusal(context: &CoreContext, provider: Option<&MusicProvider>, reason: &str) -> GestureRefusal {
    let mut daily_limit = None;
    if reason == "quota"
        && let Some(provider) = provider
    {
        daily_limit = Some(rights(context, provider).await.daily_limit)
            .filter(|limit| *limit > 0)
            .map(|limit| limit as i32);
    }
    if matches!(reason, "quota" | "forbidden") {
        forget(context);
    }
    GestureRefusal {
        reason: reason.to_owned(),
        daily_limit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rights(limit: i64, left: Option<i64>) -> MusicRights {
        MusicRights {
            daily_limit: limit,
            remaining_today: left,
            ..MusicRights::before()
        }
    }

    #[test]
    fn what_is_left_is_told_only_when_the_limit_is_near() {
        let told = |limit, left| left_to_tell(&rights(limit, Some(left)));
        assert_eq!((told(5, 3), told(5, 2), told(5, 1)), (None, Some(2), Some(1)));
        assert_eq!((told(20, 5), told(20, 4)), (None, Some(4)));
        assert_eq!((told(100, 6), told(100, 5)), (None, Some(5)));
        assert_eq!((told(10, 0), left_to_tell(&rights(0, None))), (None, None));
    }

    #[test]
    fn nothing_left_is_refused_here() {
        assert!(exhausted(&rights(5, Some(0))));
        assert!(!exhausted(&rights(5, Some(1))));
        assert!(!exhausted(&rights(0, None)));
        assert_eq!(after_one(rights(5, Some(0))).remaining_today, Some(0));
        assert_eq!(after_one(rights(0, None)).remaining_today, None);
    }
}
