//! Sur la porte : GARDER — ce que le compte peut garder (lu chez le bon
//! fournisseur, photographié pour le hors ligne), ce que le serveur a caché
//! depuis, et les gestes sur toute la file (« Tout mettre en pause »).
//!
//! Le compte est celui de l'APPAREIL ; pendant un profil, une écriture est
//! refusée (`offline_profile_session`). Avant `engineOpen` : `offline_closed`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::engine_handle::gesture;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::direct::policy::{capabilities_from_policy, policy_from_user, presets_for};
use crate::offline::engine::db::{setting_get, setting_set};
use crate::offline::engine::queue::{running_file_ids, user_paused_file_ids};
use crate::offline::engine::session;
use crate::offline::rights::{
    OFFLINE_HIDDEN_SETTING_KEY, OfflineVisibilityVerdict, apply_offline_verdict, parse_offline_hidden,
    same_offline_hidden,
};
use crate::offline::rules::js_json::js_json_parse;
use crate::offline::rules::sync::{OfflineDownloadCapabilities, no_capabilities, parse_capabilities};
use crate::offline::runtime;
use crate::offline::runtime::local::{stored, viewer, with_base, writer};
use crate::session::SessionMode;

/// La route du serveur Tentacle qui dit les droits de garder (contrat gelé).
const SERVER_CAPABILITIES_PATH: &str = "/api/downloads/capabilities";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineKeepIntent {
    /// Les droits de garder du compte de l'appareil. `refresh` : relus chez le
    /// fournisseur — le serveur Tentacle, ou Jellyfin en direct (la politique
    /// du compte) — puis photographiés ; sinon, ou si la lecture échoue, la
    /// photo (rien passé trente jours, ni pendant un profil).
    #[serde(rename = "keepCapabilities")]
    KeepCapabilities { refresh: bool },
    /// Le verdict du serveur sur les titres gardés (`LibraryVisibilityDto`) pour
    /// cette identité : ce qui est caché quitte la liste, l'état d'un titre et
    /// les sources de lecture. Rend `true` si quelque chose a changé.
    #[serde(rename = "recordOfflineVerdict")]
    RecordOfflineVerdict {
        identity: String,
        verdict: OfflineVisibilityVerdict,
    },
    /// « Tout mettre en pause » : une pause EXPLICITE de chaque transfert en
    /// cours ou en file. Rend combien.
    #[serde(rename = "pauseAll")]
    PauseAll,
    /// L'inverse : ne relance QUE ce que l'utilisateur avait mis en pause.
    #[serde(rename = "resumeAll")]
    ResumeAll,
}

/// Les droits de garder, et d'où ils viennent.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineKeepCapabilities {
    pub capabilities: OfflineDownloadCapabilities,
    /// Lus dans la photo (hors ligne, ou fournisseur injoignable).
    pub from_cache: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineKeepAnswer {
    #[serde(rename = "keepCapabilities")]
    KeepCapabilities(OfflineKeepCapabilities),
    #[serde(rename = "recordOfflineVerdict")]
    RecordOfflineVerdict(bool),
    #[serde(rename = "pauseAll")]
    PauseAll(i64),
    #[serde(rename = "resumeAll")]
    ResumeAll(i64),
}

/// Lus chez le fournisseur de la session — jamais un jeton ici.
async fn live_capabilities(context: &CoreContext) -> Result<OfflineDownloadCapabilities, Refusal> {
    let raw: Value = match context.session.mode().ok_or(Refusal("no_session"))? {
        SessionMode::Server => context.tentacle()?.get::<Value>(SERVER_CAPABILITIES_PATH).await?,
        SessionMode::Direct => {
            let user: Value = context.jellyfin()?.get("/Users/Me", &[]).await?;
            let capabilities = capabilities_from_policy(Some(&policy_from_user(&user)));
            let presets = presets_for(&capabilities);
            serde_json::json!({
                "downloads": capabilities.downloads,
                "remuxDownloads": capabilities.remux_downloads,
                "lightDownloads": capabilities.light_downloads,
                "audioConversion": capabilities.audio_conversion,
                "lightPresets": presets,
            })
        }
    };
    Ok(parse_capabilities(js_json_parse(&raw.to_string()).as_ref()))
}

/// La photo : profil (`tentacle_user`) et droits, pour le compte de l'appareil.
async fn photograph(context: &CoreContext, capabilities: &OfflineDownloadCapabilities) -> Result<(), Refusal> {
    let user_id = writer(context)?;
    let profile = context.services.store.get("tentacle_user").await.ok().flatten();
    let Some(profile) = profile else {
        return Ok(());
    };
    let policy = serde_json::to_string(capabilities).map_err(|_| Refusal("offline_storage"))?;
    let now_ms = context.now_ms();
    with_base(context, |opened| {
        stored(session::set(
            opened.engine.db(),
            &user_id,
            &profile,
            Some(&policy),
            now_ms,
        ))
    })
}

fn cached_capabilities(context: &CoreContext) -> Result<OfflineDownloadCapabilities, Refusal> {
    let Some(user_id) = viewer(context)? else {
        return Ok(no_capabilities());
    };
    let now_ms = context.now_ms();
    let photo = with_base(context, |opened| {
        stored(session::get(opened.engine.db(), &user_id, now_ms))
    })?;
    Ok(match photo {
        Some(photo) if !photo.expired => match photo.policy_json.as_deref().and_then(js_json_parse) {
            Some(policy) => parse_capabilities(Some(&policy)),
            None => no_capabilities(),
        },
        _ => no_capabilities(),
    })
}

pub(super) async fn keep_capabilities(
    context: &CoreContext,
    refresh: bool,
) -> Result<OfflineKeepCapabilities, Refusal> {
    if refresh
        && viewer(context)?.is_some()
        && let Ok(capabilities) = live_capabilities(context).await
    {
        // Une photo manquée n'empêche pas de rendre les droits lus.
        let _ = photograph(context, &capabilities).await;
        return Ok(OfflineKeepCapabilities {
            capabilities,
            from_cache: false,
        });
    }
    Ok(OfflineKeepCapabilities {
        capabilities: cached_capabilities(context)?,
        from_cache: true,
    })
}

fn record_verdict(context: &CoreContext, identity: &str, verdict: &OfflineVisibilityVerdict) -> Result<bool, Refusal> {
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
        runtime::announce_changed(context);
    }
    Ok(changed)
}

/// Le même geste sur chaque fichier de la liste ; rend combien.
fn on_each(context: &CoreContext, ids: Vec<i64>, resume: bool) -> Result<i64, Refusal> {
    let count = i64::try_from(ids.len()).unwrap_or(i64::MAX);
    for file_id in ids {
        gesture(context, |engine, now_ms| {
            if resume {
                engine.resume(file_id, now_ms)
            } else {
                engine.pause(file_id, now_ms)
            }
        })?;
    }
    Ok(count)
}

pub async fn handle(context: &CoreContext, intent: OfflineKeepIntent) -> Result<OfflineKeepAnswer, Refusal> {
    // La session a changé : à qui appartient le hors ligne est relu d'abord.
    runtime::follow_session(context).await;
    Ok(match intent {
        OfflineKeepIntent::KeepCapabilities { refresh } => {
            OfflineKeepAnswer::KeepCapabilities(keep_capabilities(context, refresh).await?)
        }
        OfflineKeepIntent::RecordOfflineVerdict { identity, verdict } => {
            OfflineKeepAnswer::RecordOfflineVerdict(record_verdict(context, &identity, &verdict)?)
        }
        OfflineKeepIntent::PauseAll => {
            let ids = with_base(context, |opened| stored(running_file_ids(opened.engine.db())))?;
            OfflineKeepAnswer::PauseAll(on_each(context, ids, false)?)
        }
        OfflineKeepIntent::ResumeAll => {
            let ids = with_base(context, |opened| stored(user_paused_file_ids(opened.engine.db())))?;
            OfflineKeepAnswer::ResumeAll(on_each(context, ids, true)?)
        }
    })
}
