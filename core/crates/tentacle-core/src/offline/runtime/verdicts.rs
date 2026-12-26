//! LES DROITS sur les titres gardés : le serveur les juge pour le compte de l'appareil (`POST
//! /api/library/visibility`, capacité `offline.verdicts`), et son verdict fait foi hors ligne (`rights`).
//!
//! L'app mobile le demandait depuis un écran ; le moteur le fait seul : à chaque retour en ligne, à chaque
//! titre arrivé ou retiré, et quand l'app apprend qu'un droit a changé (`refreshOfflineVerdicts`). Une
//! panne laisse le dernier verdict en vigueur.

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

/// La file a bougé : un titre de plus ou de moins se juge à son tour.
pub(super) fn kept_changed(context: &CoreContext) {
    let judged = context.read_state(|state: &OfflineState| state.local.judged.clone());
    // Rien de jugé encore : le prochain retour en ligne s'en charge.
    let Some(judged) = judged else { return };
    if kept(context).is_none_or(|(_, ids)| ids == judged) {
        return;
    }
    // Une panne ne se retente pas à chaque octet reçu : le retour en ligne, lui, rejuge tout.
    context.with_state(|state: &mut OfflineState| state.local.judged = None);
    let task = context.clone();
    context.tasks.spawn(async move {
        let _ = judge(&task).await;
    });
}
