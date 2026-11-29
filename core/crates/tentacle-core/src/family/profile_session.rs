//! La SESSION DE PROFIL d'un appareil hors TV (bureau, mobile, web) — l'app
//! ouverte au nom d'un autre profil de la famille que le compte qui s'y est
//! connecté. Pendant de `profileSessionStore.ts` : la LECTURE et l'ÉCRITURE
//! pures de son stockage — les clés entrent, les écritures sortent.
//!
//! - `tentacle_token` / `tentacle_user` : la session ACTIVE ;
//! - `tentacle_account_session` : la session PERSONNELLE mise de côté le temps
//!   du profil (un SECRET : le mobile la range au trousseau) ;
//! - `tentacle_profile_session` : la marque du profil actif ;
//! - `tentacle_device_id_jf` : l'identité Jellyfin adoptée, qui suit la session.
//!
//! ⚠️ Ces clés et les champs de leurs JSON traversent : jamais renommés.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

pub const PROFILE_SESSION_KEY: &str = "tentacle_profile_session";
pub const ACCOUNT_SESSION_KEY: &str = "tentacle_account_session";
pub const TOKEN_KEY: &str = "tentacle_token";
pub const USER_KEY: &str = "tentacle_user";
pub const DEVICE_ID_KEY: &str = "tentacle_device_id_jf";

/// Ce que l'appareil garde de la session, tel qu'il est stocké.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct SessionKeys {
    pub token: Option<String>,
    pub user: Option<String>,
    pub account_session: Option<String>,
    pub profile_session: Option<String>,
    pub device_id: Option<String>,
}

/// Une écriture dans le stockage : `value` absent, la clé est retirée.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KeyWrite {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    pub value: Option<String>,
}

pub(super) fn set(key: &'static str, value: String) -> KeyWrite {
    KeyWrite {
        key,
        value: Some(value),
    }
}

pub(super) fn remove(key: &'static str) -> KeyWrite {
    KeyWrite { key, value: None }
}

/// Le profil dont la session est active.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ActiveProfile {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub color: String,
    pub image_tag: Option<String>,
    pub has_pin: bool,
    /// Un invité que la session personnelle de l'appareil peut habiller ;
    /// absent d'une marque d'avant la 1.30.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub photo_editable: Option<bool>,
}

/// Ce que le serveur rend en ouvrant le profil d'un autre.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProfileGrant {
    pub token: String,
    pub user: GrantUser,
    pub profile: ActiveProfile,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GrantUser {
    pub id: String,
    pub name: String,
}

/// La marque du profil face à la session ACTIVE : `none` (la session
/// personnelle), `active`, `stale` (la marque d'un profil, mais la session
/// active est celle d'un AUTRE compte), `unreadable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ProfileMarkerState {
    None,
    Active,
    Stale,
    Unreadable,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProfileMarker {
    pub state: ProfileMarkerState,
    pub profile: Option<ActiveProfile>,
}

/// Le compte (`Id`) d'un `tentacle_user` ; rien s'il est absent ou illisible.
pub fn stored_user_id_of(raw: Option<&str>) -> Option<String> {
    let user: Value = serde_json::from_str(raw.filter(|text| !text.is_empty())?).ok()?;
    user.get("Id")?.as_str().filter(|id| !id.is_empty()).map(str::to_owned)
}

/// Une marque lisible : un identifiant non vide, un nom, un rôle et une couleur.
fn active_profile_of_marker(raw: &str) -> Option<ActiveProfile> {
    let parsed: Value = serde_json::from_str(raw).ok()?;
    let fields = parsed.as_object()?;
    let text = |key: &str| fields.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(ActiveProfile {
        id: text("id").filter(|id| !id.is_empty())?,
        name: text("name")?,
        kind: text("kind")?,
        color: text("color")?,
        image_tag: text("imageTag"),
        has_pin: fields.get("hasPin") == Some(&Value::Bool(true)),
        photo_editable: fields.get("photoEditable").and_then(Value::as_bool),
    })
}

pub fn profile_marker_in(keys: &SessionKeys) -> ProfileMarker {
    let marker = |state, profile| ProfileMarker { state, profile };
    let Some(raw) = keys.profile_session.as_deref() else {
        return marker(ProfileMarkerState::None, None);
    };
    let Some(profile) = active_profile_of_marker(raw) else {
        return marker(ProfileMarkerState::Unreadable, None);
    };
    if stored_user_id_of(keys.user.as_deref()).as_deref() != Some(profile.id.as_str()) {
        return marker(ProfileMarkerState::Stale, None);
    }
    marker(ProfileMarkerState::Active, Some(profile))
}

/// La session personnelle mise de côté. `token` absent : le serveur la garde (le web).
pub(super) struct Stash {
    pub(super) token: Option<String>,
    pub(super) user: String,
    pub(super) device_id: Option<String>,
    pub(super) held_by_server: bool,
}

pub(super) fn read_stash(keys: &SessionKeys) -> Option<Stash> {
    let parsed: Value = serde_json::from_str(keys.account_session.as_deref()?).ok()?;
    let user = parsed.get("user")?.as_str()?.to_owned();
    let device_id = parsed.get("deviceId").and_then(Value::as_str).map(str::to_owned);
    if parsed.get("held").and_then(Value::as_str) == Some("server") {
        return Some(Stash {
            token: None,
            user,
            device_id,
            held_by_server: true,
        });
    }
    let token = parsed
        .get("token")?
        .as_str()
        .filter(|token| !token.is_empty())?
        .to_owned();
    Some(Stash {
        token: Some(token),
        user,
        device_id,
        held_by_server: false,
    })
}

fn in_profile(keys: &SessionKeys) -> bool {
    profile_marker_in(keys).profile.is_some()
}

/// Pendant un profil, le jeton du compte est-il dans la réserve du SERVEUR (le web) ?
pub fn account_escrowed_in(keys: &SessionKeys) -> bool {
    in_profile(keys) && read_stash(keys).is_some_and(|stash| stash.held_by_server)
}

/// La session personnelle mise de côté pendant un profil.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AccountSession {
    pub token: Option<String>,
    pub user: String,
}

pub fn account_session_in(keys: &SessionKeys) -> Option<AccountSession> {
    read_stash(keys).map(|stash| AccountSession {
        token: stash.token,
        user: stash.user,
    })
}

/// Le jeton de la session PERSONNELLE : celui mis de côté pendant un profil, sinon le jeton actif.
pub fn account_token_in(keys: &SessionKeys) -> Option<String> {
    if in_profile(keys) {
        read_stash(keys).and_then(|stash| stash.token)
    } else {
        keys.token.clone()
    }
}

/// Le compte de l'application (celui qui s'y est connecté), même pendant un profil.
pub fn account_user_id_in(keys: &SessionKeys) -> Option<String> {
    if in_profile(keys) {
        stored_user_id_of(read_stash(keys).map(|stash| stash.user).as_deref())
    } else {
        stored_user_id_of(keys.user.as_deref())
    }
}
