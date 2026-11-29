//! Le stockage de SESSION vu par le hors ligne : qui est le compte de
//! l'appareil, et une session de profil est-elle ouverte ?
//!
//! Portage à l'identique de la part LUE par le hors ligne de
//! `family/profileSessionStore.ts` (shared) : `profileMarkerIn`, la réserve
//! (`readStash`), `accountTokenIn`, `accountUserIdIn`. L'écriture (entrer dans
//! un profil, revenir au compte) n'est pas d'ici.
//!
//! Le cœur ne lit pas le stockage : l'appelant lit les quatre clés et les
//! donne ; une clé absente vaut `null`, comme `getItem`.
//!
//! ⚠️ Ces clés sont traversées par une chaîne : jamais renommées.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_json::{JsValue, js_json_parse};

pub const OFFLINE_PROFILE_SESSION_KEY: &str = "tentacle_profile_session";
pub const OFFLINE_ACCOUNT_SESSION_KEY: &str = "tentacle_account_session";
pub const OFFLINE_TOKEN_KEY: &str = "tentacle_token";
pub const OFFLINE_USER_KEY: &str = "tentacle_user";

/// Les quatre valeurs du stockage de session, telles que `getItem` les rend.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineSessionStorage {
    /// Le jeton de la session ACTIVE.
    #[serde(default, rename = "tentacle_token")]
    #[ts(optional = nullable)]
    pub token: Option<String>,
    /// Le compte de la session ACTIVE (`{ Id, Name… }` en JSON).
    #[serde(default, rename = "tentacle_user")]
    #[ts(optional = nullable)]
    pub user: Option<String>,
    /// La marque du profil ouvert par « Qui regarde ? ».
    #[serde(default, rename = "tentacle_profile_session")]
    #[ts(optional = nullable)]
    pub profile_session: Option<String>,
    /// La session personnelle mise de côté le temps du profil.
    #[serde(default, rename = "tentacle_account_session")]
    #[ts(optional = nullable)]
    pub account_session: Option<String>,
}

/// La marque du profil face à la session active :
/// - `none` : aucune marque — la session personnelle ;
/// - `active` : la marque d'un profil, et la session active est la sienne ;
/// - `stale` : la marque d'un profil, mais la session active est celle d'un
///   AUTRE compte — un reste que personne n'emploie ;
/// - `unreadable` : une marque illisible.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineProfileMarkerState {
    None,
    Active,
    Stale,
    Unreadable,
}

/// `typeof value.key === "string"` : la chaîne, sinon rien.
fn string_field<'a>(value: &'a JsValue, key: &str) -> Option<&'a str> {
    value.field(key).and_then(JsValue::as_str)
}

/// Le compte (`Id`) d'un `tentacle_user` ; `None` s'il est absent ou illisible.
pub fn stored_user_id_of(raw: Option<&str>) -> Option<String> {
    let raw = raw.filter(|raw| !raw.is_empty())?;
    let parsed = js_json_parse(raw)?;
    let id = string_field(&parsed, "Id")?;
    (!id.is_empty()).then(|| id.to_owned())
}

/// L'`id` de la marque si elle a la forme d'un profil actif (`isActiveProfile`).
fn active_profile_id(parsed: &JsValue) -> Option<&str> {
    let id = string_field(parsed, "id").filter(|id| !id.is_empty())?;
    let complete = ["name", "kind", "color"]
        .iter()
        .all(|key| string_field(parsed, key).is_some());
    complete.then_some(id)
}

/// L'état de la marque du profil (`profileMarkerIn(store).state`).
pub fn profile_marker_state_in(storage: &OfflineSessionStorage) -> OfflineProfileMarkerState {
    let Some(raw) = storage.profile_session.as_deref() else {
        return OfflineProfileMarkerState::None;
    };
    let parsed = js_json_parse(raw);
    let Some(profile_id) = parsed.as_ref().and_then(active_profile_id) else {
        return OfflineProfileMarkerState::Unreadable;
    };
    if stored_user_id_of(storage.user.as_deref()).as_deref() != Some(profile_id) {
        return OfflineProfileMarkerState::Stale;
    }
    OfflineProfileMarkerState::Active
}

/// La session personnelle mise de côté ; `token` absent : le serveur la garde
/// (le web, `held: "server"`).
struct Stash {
    token: Option<String>,
    user: String,
}

fn read_stash(storage: &OfflineSessionStorage) -> Option<Stash> {
    // `JSON.parse(getItem(…) ?? "null")` : une réserve absente vaut `null`.
    let parsed = js_json_parse(storage.account_session.as_deref().unwrap_or("null"))?;
    let user = string_field(&parsed, "user")?.to_owned();
    if string_field(&parsed, "held") == Some("server") {
        return Some(Stash { token: None, user });
    }
    let token = string_field(&parsed, "token").filter(|token| !token.is_empty())?;
    Some(Stash {
        token: Some(token.to_owned()),
        user,
    })
}

/// Le jeton de la session PERSONNELLE : celui mis de côté pendant un profil,
/// sinon le jeton actif.
pub fn account_token_in(storage: &OfflineSessionStorage) -> Option<String> {
    if profile_marker_state_in(storage) == OfflineProfileMarkerState::Active {
        return read_stash(storage).and_then(|stash| stash.token);
    }
    storage.token.clone()
}

/// Le compte de l'application (celui qui s'y est connecté), même pendant un profil.
pub fn account_user_id_in(storage: &OfflineSessionStorage) -> Option<String> {
    if profile_marker_state_in(storage) == OfflineProfileMarkerState::Active {
        return stored_user_id_of(read_stash(storage).map(|stash| stash.user).as_deref());
    }
    stored_user_id_of(storage.user.as_deref())
}
