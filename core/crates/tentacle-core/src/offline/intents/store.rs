//! Sur la porte : ce que la base locale range À CÔTÉ des titres — la photo
//! de session hors ligne (profil et droits par compte, SANS secret, trente
//! jours glissants) et les réglages (table `settings`).
//!
//! Ils vivent dans `tentacle-local.db` pour survivre à « Vider le cache »,
//! comme les titres eux-mêmes ; le cœur tenant cette base, c'est par ici
//! qu'un client les lit et les écrit. Avant `engineOpen` : `offline_closed`.
//!
//! ⚠️ Les clés des réglages TRAVERSENT : ce sont celles que les appareils ont
//! déjà (`storage_root`, `wifi_only`, `background_transfers`, `rights_hidden`,
//! `hevc_tag_repair`, `autoplay_config`, `resume-token:…`, les caches de
//! préférences par compte…). Le cœur ne les interprète pas ici et n'en
//! renomme aucune.

use std::collections::BTreeMap;

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::engine::db::{DbResult, setting_get, setting_set};
use crate::offline::engine::session::{self, OfflineCachedSession};
use crate::offline::runtime;
use crate::offline::runtime::device;
use crate::offline::runtime::local::{stored, viewer, with_base, writer};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineStoreIntent {
    /// La photo de session du compte de l'appareil ; `expired` : passé trente
    /// jours sans contact avec le serveur, l'interface exige une reconnexion
    /// en ligne (l'entrée est gardée). `null` : jamais photographié — ou un
    /// profil est ouvert.
    #[serde(rename = "sessionCacheGet")]
    SessionCacheGet,
    /// Écrit (ou repousse) la photo, à chaque contact réussi avec le serveur.
    /// `policyJson` absent : les droits déjà connus sont gardés.
    #[serde(rename = "sessionCacheSet", rename_all = "camelCase")]
    SessionCacheSet {
        profile_json: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        policy_json: Option<String>,
    },
    #[serde(rename = "sessionCacheClear")]
    SessionCacheClear,
    /// Un réglage de la base locale ; `null` : jamais écrit.
    #[serde(rename = "settingGet")]
    SettingGet { key: String },
    #[serde(rename = "settingSet")]
    SettingSet { key: String, value: String },
    /// Oublie un réglage (un jeton de reprise consommé, un cache vidé).
    #[serde(rename = "settingRemove")]
    SettingRemove { key: String },
    /// TOUS les réglages, d'un coup : le miroir que l'app lit en synchrone
    /// (« Wi-Fi seulement », jetons de reprise, caches de préférences…).
    #[serde(rename = "settingsAll")]
    SettingsAll,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineStoreAnswer {
    #[serde(rename = "sessionCacheGet")]
    SessionCacheGet(Option<OfflineCachedSession>),
    #[serde(rename = "sessionCacheSet")]
    SessionCacheSet(()),
    #[serde(rename = "sessionCacheClear")]
    SessionCacheClear(()),
    #[serde(rename = "settingGet")]
    SettingGet(Option<String>),
    #[serde(rename = "settingSet")]
    SettingSet(()),
    #[serde(rename = "settingRemove")]
    SettingRemove(()),
    #[serde(rename = "settingsAll")]
    SettingsAll(BTreeMap<String, String>),
}

/// Le `DELETE FROM settings` que le mobile faisait lui-même (`prefsCache.ts`,
/// `resumeTokens.ts`) : `core/db.ts` n'a jamais eu de `settingRemove`.
fn setting_remove(db: &Connection, key: &str) -> DbResult<()> {
    db.execute("DELETE FROM settings WHERE key = ?", params![key])?;
    Ok(())
}

/// La table `settings` entière (quelques clés : réglages, jetons, caches).
fn settings_all(db: &Connection) -> DbResult<BTreeMap<String, String>> {
    let mut statement = db.prepare("SELECT key, value FROM settings")?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
    rows.collect::<Result<BTreeMap<_, _>, _>>()
}

pub async fn handle(context: &CoreContext, intent: OfflineStoreIntent) -> Result<OfflineStoreAnswer, Refusal> {
    // La session a changé : à qui appartient le hors ligne est relu d'abord.
    runtime::follow_session(context).await;
    let now_ms = context.now_ms();
    Ok(match intent {
        OfflineStoreIntent::SessionCacheGet => OfflineStoreAnswer::SessionCacheGet(match viewer(context)? {
            Some(user_id) => with_base(context, |opened| {
                stored(session::get(opened.engine.db(), &user_id, now_ms))
            })?,
            None => None,
        }),
        OfflineStoreIntent::SessionCacheSet {
            profile_json,
            policy_json,
        } => {
            let user_id = writer(context)?;
            with_base(context, |opened| {
                stored(session::set(
                    opened.engine.db(),
                    &user_id,
                    &profile_json,
                    policy_json.as_deref(),
                    now_ms,
                ))
            })?;
            OfflineStoreAnswer::SessionCacheSet(())
        }
        OfflineStoreIntent::SessionCacheClear => {
            let user_id = writer(context)?;
            with_base(context, |opened| stored(session::clear(opened.engine.db(), &user_id)))?;
            OfflineStoreAnswer::SessionCacheClear(())
        }
        OfflineStoreIntent::SettingGet { key } => OfflineStoreAnswer::SettingGet(with_base(context, |opened| {
            stored(setting_get(opened.engine.db(), &key))
        })?),
        OfflineStoreIntent::SettingSet { key, value } => {
            with_base(context, |opened| stored(setting_set(opened.engine.db(), &key, &value)))?;
            // « Wi-Fi seulement », « Continuer en arrière-plan » : ils valent tout de suite.
            device::apply(context);
            OfflineStoreAnswer::SettingSet(())
        }
        OfflineStoreIntent::SettingRemove { key } => {
            with_base(context, |opened| stored(setting_remove(opened.engine.db(), &key)))?;
            OfflineStoreAnswer::SettingRemove(())
        }
        OfflineStoreIntent::SettingsAll => {
            OfflineStoreAnswer::SettingsAll(with_base(context, |opened| stored(settings_all(opened.engine.db())))?)
        }
    })
}
