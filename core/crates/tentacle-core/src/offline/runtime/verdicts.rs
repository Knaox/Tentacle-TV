//! LES DROITS sur les titres gardés : le serveur les juge pour le compte de l'appareil (`POST
//! /api/library/visibility`, capacité `offline.verdicts`), et son verdict fait foi hors ligne (`rights`).
//!
//! L'app mobile le demandait depuis un écran ; le moteur le fait seul : à chaque retour en ligne, à chaque
//! titre arrivé ou retiré, et quand l'app apprend qu'un droit a changé (`refreshOfflineVerdicts`). Une
//! panne laisse le dernier verdict en vigueur.
//!
//! Un serveur dont le Jellyfin se tait répond « caché » dans le doute (docs/DROITS-UTILISATEURS.md § 1). On
//! l'applique, et on repose la question : ce qu'on a gardé ne disparaît pas pour un serveur essoufflé.

use serde_json::json;

use super::local::{stored, viewer, with_base};
use super::step::announce_changed;
use crate::connectivity::offline_now;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::engine::db::{setting_get, setting_set};
use crate::offline::engine::reconcile::complete_item_ids;
use crate::offline::rights::{
    OFFLINE_HIDDEN_SETTING_KEY, OfflineVisibilityVerdict, apply_offline_verdict, parse_offline_hidden,
    same_offline_hidden,
};
use crate::offline::state::OfflineState;

const CAPABILITY: &str = "offline.verdicts";
const PATH: &str = "/api/library/visibility";
/// Le plafond du serveur par demande (`LIBRARY_VISIBILITY_MAX_ITEMS`).
const MAX_ITEMS: usize = 200;

/// Des titres viennent d'être cachés : la question se repose, deux fois.
const ASK_AGAIN_MS: [u64; 2] = [45_000, 300_000];

/// Entre deux jugements d'arrivées : vingt musiques gardées d'un coup se jugent en deux ou trois fois, pas en vingt.
const ARRIVALS_REST_MS: i64 = 10_000;

/// Retient le verdict ; vrai s'il a changé quelque chose, et les listes se relisent.
pub fn record(context: &CoreContext, identity: &str, verdict: &OfflineVisibilityVerdict) -> Result<bool, Refusal> {
    let changed = with_base(context, |opened| {
        let db = opened.engine.db();
        let before = parse_offline_hidden(stored(setting_get(db, OFFLINE_HIDDEN_SETTING_KEY))?.as_deref());
        let next = apply_offline_verdict(&before, identity, verdict);
        if same_offline_hidden(&before, &next) {
            return Ok(false);
        }
        let json = serde_json::to_string(&next).map_err(|_| Refusal("offline_storage"))?;
        stored(setting_set(db, OFFLINE_HIDDEN_SETTING_KEY, &json))?;
        Ok(true)
    })?;
    if changed {
        announce_changed(context);
    }
    Ok(changed)
}

fn kept(context: &CoreContext) -> Option<(String, Vec<String>)> {
    let user_id = viewer(context).ok().flatten()?;
    let ids = with_base(context, |opened| {
        stored(complete_item_ids(opened.engine.db(), &user_id))
    })
    .ok()?;
    Some((user_id, ids))
}

/// Demande le verdict et le retient. Rien à demander (hors ligne, serveur d'avant, profil) : faux.
pub async fn judge(context: &CoreContext) -> Result<bool, Refusal> {
    let before = hidden_now(context);
    let changed = ask(context).await?;
    if changed && hidden_now(context) > before {
        ask_again(context);
    }
    Ok(changed)
}

/// Combien de titres sont cachés à ce compte.
fn hidden_now(context: &CoreContext) -> usize {
    let Some(user_id) = viewer(context).ok().flatten() else {
        return 0;
    };
    with_base(context, |opened| {
        let raw = stored(setting_get(opened.engine.db(), OFFLINE_HIDDEN_SETTING_KEY))?;
        let map = parse_offline_hidden(raw.as_deref());
        Ok(map.get(&user_id.replace('-', "").to_lowercase()).map_or(0, Vec::len))
    })
    .unwrap_or(0)
}

fn ask_again(context: &CoreContext) {
    if context.with_state(|state: &mut OfflineState| std::mem::replace(&mut state.local.asking_again, true)) {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        for delay in ASK_AGAIN_MS {
            task.timers.wait(delay).await;
            // Rendus, ou plus rien à demander ici : la suite ne servirait à rien.
            if hidden_now(&task) == 0 || ask(&task).await.is_ok_and(|changed| changed) {
                break;
            }
        }
        task.with_state(|state: &mut OfflineState| state.local.asking_again = false);
    });
}

async fn ask(context: &CoreContext) -> Result<bool, Refusal> {
    if offline_now(context) || !context.capabilities.server_has(CAPABILITY) {
        return Ok(false);
    }
    let Some((user_id, ids)) = kept(context) else {
        return Ok(false);
    };
    let mut verdict = OfflineVisibilityVerdict::default();
    for chunk in ids.chunks(MAX_ITEMS) {
        let said: OfflineVisibilityVerdict = context.tentacle()?.post(PATH, &json!({ "itemIds": chunk })).await?;
        verdict.hidden.extend(said.hidden);
    }
    context.with_state(|state: &mut OfflineState| state.local.judged = Some(ids));
    record(context, &user_id, &verdict)
}

/// La file a bougé : un titre de plus ou de moins se juge à son tour. Le premier tout de suite, ceux qui le suivent de près
/// ensemble : chaque demande porte TOUS les titres gardés.
pub(super) fn kept_changed(context: &CoreContext) {
    let (judged, at) =
        context.read_state(|state: &OfflineState| (state.local.judged.clone(), state.local.arrivals_judged_at));
    // Rien de jugé encore : le prochain retour en ligne s'en charge.
    let Some(judged) = judged else { return };
    if kept(context).is_none_or(|(_, ids)| ids == judged) {
        return;
    }
    // Une panne ne se retente pas à chaque octet reçu : le retour en ligne, lui, rejuge tout.
    context.with_state(|state: &mut OfflineState| state.local.judged = None);
    let rest = at.map_or(0, |at| {
        (at + ARRIVALS_REST_MS - context.now_ms()).clamp(0, ARRIVALS_REST_MS)
    });
    let task = context.clone();
    context.tasks.spawn(async move {
        if rest > 0 {
            task.timers.wait(rest.unsigned_abs()).await;
        }
        let now = task.now_ms();
        task.with_state(|state: &mut OfflineState| state.local.arrivals_judged_at = Some(now));
        let _ = judge(&task).await;
    });
}
