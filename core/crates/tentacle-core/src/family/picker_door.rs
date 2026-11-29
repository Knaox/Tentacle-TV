//! « QUI REGARDE ? » AVEC UN SERVEUR TENTACLE, pour les écrans sans TypeScript (bureau
//! Dioxus, web Rust) — `pickerGateway.ts`, `usePickFlow.ts` et `commitPick.ts` du bureau
//! d'avant, en un geste du moteur : la famille du compte (`pickerProfiles`, avec le jeton
//! PERSONNEL, même pendant la session d'un profil), puis le choix d'un profil
//! (`pickProfile`) et la BASCULE de la session — le profil d'un autre : son jeton devient
//! celui de l'app, la session personnelle mise de côté ; son propre profil depuis un autre :
//! la session personnelle reprend. Les clés s'écrivent ici (`enter_profile`,
//! `return_to_account`), puis la session est relue : `session/changed` le dit à tous.
//! Jamais un jeton ni un code PIN dans une réponse : le serveur juge le code.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::iso_date::js_date_parse;
use super::picker::PickerStay;
use super::picker_device_store::write_choice;
use super::picker_mirror::{keep_listing, view_of};
pub use super::picker_setting::PickerLaunchSetting;
pub use super::picker_tiles::{PickerTile, tiles_of};
use super::profile_refusal::{ProfileRefusal, profile_refusal_of};
use super::profile_session::account_user_id_in;
use super::profile_session::{
    ACCOUNT_SESSION_KEY, ActiveProfile, DEVICE_ID_KEY, GrantUser, KeyWrite, PROFILE_SESSION_KEY, ProfileGrant,
    SessionKeys, TOKEN_KEY, USER_KEY, account_token_in, profile_marker_in,
};
use super::profile_session_write::{enter_profile, forget_profile_session, return_to_account};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{HostError, HttpMethod, Platform};
use crate::session::{SessionIntent, TentacleAccess, TentacleClient};

/// Le nom d'appareil donné au serveur (le tableau de bord de Jellyfin) au plus.
const DEVICE_NAME_MAX: usize = 64;

/// La famille du compte, telle que « Qui regarde ? » la montre.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PickerProfilesView {
    /// Dans l'ordre du serveur : le propriétaire, les membres, les invités.
    pub tiles: Vec<PickerTile>,
    /// « Qui regarde ? » proposé d'office à l'ouverture : deux profils au moins, l'administration
    /// le permet et le propose, et CET appareil n'a pas choisi « Ne plus proposer ».
    pub shows_at_launch: bool,
    /// La case « Ne plus proposer à la prochaine ouverture », à l'arrivée sur l'écran ; `None` :
    /// l'administration ne le propose pas d'office (pas de case).
    pub stay_initial: Option<bool>,
    /// Le profil du compte lui-même, et celui en cours sur cet appareil.
    pub personal_profile_id: Option<String>,
    pub current_profile_id: Option<String>,
    /// « Changer de profil » et « Demander qui regarde à l'ouverture » (`useAskAtLaunch`).
    pub launch_setting: PickerLaunchSetting,
}

/// Ce qu'est devenu le choix.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum PickOutcome {
    /// Son propre profil, depuis la session personnelle : rien ne bascule.
    Stay,
    /// La session a basculé (un autre profil, ou retour au compte) : l'app repart à son nom.
    Switched,
    /// Refusé par le serveur (code faux, bloqué, profil retiré, hors ligne…) ; un blocage dit
    /// jusqu'à quand (ms), pour l'écrire à l'heure de l'appareil.
    Refused {
        refusal: ProfileRefusal,
        locked_until_ms: Option<i64>,
    },
}

fn host_refusal(error: HostError) -> Refusal {
    Refusal(error.code())
}

/// Les clés de la session, telles que l'appareil les garde (le jeton au coffre).
pub(super) async fn keys_of(context: &CoreContext) -> Result<SessionKeys, Refusal> {
    let store = &context.services.store;
    let get = |key: &'static str| async move { store.get(key).await.map_err(host_refusal) };
    Ok(SessionKeys {
        token: get(TOKEN_KEY).await?,
        user: get(USER_KEY).await?,
        account_session: get(ACCOUNT_SESSION_KEY).await?,
        profile_session: get(PROFILE_SESSION_KEY).await?,
        device_id: get(DEVICE_ID_KEY).await?,
    })
}

/// Le serveur de la session, joint avec le jeton PERSONNEL (les routes `personal`).
pub(super) fn personal_client(context: &CoreContext, keys: &SessionKeys) -> Result<TentacleClient, Refusal> {
    let active = context.tentacle().map_err(|error| Refusal(error.code()))?;
    let token = account_token_in(keys).ok_or(Refusal("family_no_personal_session"))?;
    Ok(TentacleClient::new(
        context,
        TentacleAccess {
            server_url: active.access().server_url.clone(),
            token: Some(token),
            with_credentials: active.access().with_credentials,
        },
    ))
}

pub(super) async fn platform_of(context: &CoreContext) -> &'static str {
    match context.services.device().await.map(|device| device.platform) {
        Ok(Platform::Web) => "web",
        _ => "desktop",
    }
}

pub async fn picker_profiles(context: &CoreContext) -> Result<PickerProfilesView, Refusal> {
    let keys = keys_of(context).await?;
    let client = personal_client(context, &keys)?;
    let platform = platform_of(context).await;
    let path = "/api/family/picker/profiles";
    let request = client.request(HttpMethod::Get, path, &[("platform", platform)]);
    let response = context
        .host
        .http
        .send(request)
        .await
        .map_err(|error| Refusal(error.code()))?;
    if !response.is_success() {
        return Err(Refusal(
            crate::session::TentacleError::from_status(response.status).code(),
        ));
    }
    let listing: Value = response.json().ok_or(Refusal("server_unreadable"))?;
    let (server, account) = (
        client.access().server_url.clone(),
        account_user_id_in(&keys).unwrap_or_default(),
    );
    // Gardée sur la machine : la prochaine ouverture décide sans attendre (`picker_mirror`).
    keep_listing(context, &server, &account, &listing).await;
    view_of(context, &listing, &server, &account).await
}

/// La marque du profil choisi (`activeProfileOf`) d'après le profil que le serveur rend.
fn active_profile_of(profile: &Value) -> Option<ActiveProfile> {
    let text = |key: &str| profile.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(ActiveProfile {
        id: text("userId").filter(|id| !id.is_empty())?,
        name: text("name").unwrap_or_default(),
        kind: text("kind").unwrap_or_default(),
        color: text("color").unwrap_or_default(),
        image_tag: text("imageTag"),
        has_pin: profile.get("hasPin") == Some(&Value::Bool(true)),
        photo_editable: profile.get("photoEditable").and_then(Value::as_bool),
    })
}

/// Les écritures de la bascule, d'après la réponse du serveur ; `None` : rien ne bascule.
pub fn switch_writes(keys: &SessionKeys, picked: &Value) -> Result<Option<Vec<KeyWrite>>, Refusal> {
    let unreadable = || Refusal("server_unreadable");
    if picked.get("personal") == Some(&Value::Bool(true)) {
        if profile_marker_in(keys).profile.is_none() {
            return Ok(None);
        }
        let restored = picked.get("token").and_then(Value::as_str);
        return return_to_account(keys, restored)
            .map(Some)
            .ok_or(Refusal(super::session_door::REFUSAL_PROFILE_SESSION));
    }
    let token = picked.get("token").and_then(Value::as_str).ok_or_else(unreadable)?;
    let user = picked.get("user").ok_or_else(unreadable)?;
    let text = |key: &str| user.get(key).and_then(Value::as_str).map(str::to_owned);
    let grant = ProfileGrant {
        token: token.to_owned(),
        user: GrantUser {
            id: text("id").ok_or_else(unreadable)?,
            name: text("name").unwrap_or_default(),
        },
        profile: picked
            .get("profile")
            .and_then(active_profile_of)
            .ok_or_else(unreadable)?,
    };
    enter_profile(keys, &grant, false)
        .map(Some)
        .ok_or(Refusal(super::session_door::REFUSAL_PROFILE_SESSION))
}

/// `offlineSessionFallback` (`offline/accountFallback.ts`) : la séance d'un profil rend la session au
/// compte de l'appareil, sans le serveur — d'après la réserve du compte (`return_to_account`), puis la
/// session relue du stockage. Faux : pas de séance de profil, ou rien à restaurer.
pub async fn fall_back_to_account(context: &CoreContext) -> Result<bool, Refusal> {
    let keys = keys_of(context).await?;
    if profile_marker_in(&keys).profile.is_none() {
        return Ok(false);
    }
    let Some(writes) = return_to_account(&keys, None) else {
        return Ok(false);
    };
    let store = &context.services.store;
    for write in writes {
        match write.value {
            Some(value) => store.set(write.key, &value).await.map_err(host_refusal)?,
            None => store.remove(write.key).await.map_err(host_refusal)?,
        }
    }
    crate::session::handle(context, SessionIntent::Restore).await?;
    Ok(true)
}

/// « Se déconnecter » depuis la séance d'un PROFIL (D-27, décision de Damien du 23/11 : CEF ne
/// l'offrait pas) : la séance de profil s'oublie (marque ET réserve) et rend le jeton PERSONNEL
/// mis de côté, pour que le compte de l'appareil dise au revoir lui aussi. `None` : pas de
/// séance de profil, ou le serveur garde le jeton du compte (le web).
pub(crate) async fn forget_profile_for_logout(context: &CoreContext) -> Option<String> {
    let keys = keys_of(context).await.ok()?;
    if keys.account_session.is_none() && keys.profile_session.is_none() {
        return None;
    }
    let personal = account_token_in(&keys).filter(|token| keys.token.as_deref() != Some(token.as_str()));
    let store = &context.services.store;
    for write in forget_profile_session() {
        let _ = store.remove(write.key).await;
    }
    personal
}

pub async fn pick_profile(
    context: &CoreContext,
    profile_id: &str,
    pin: Option<&str>,
    device_name: Option<&str>,
    stay: Option<bool>,
) -> Result<PickOutcome, Refusal> {
    let keys = keys_of(context).await?;
    let client = personal_client(context, &keys)?;
    let (server, account) = (
        client.access().server_url.clone(),
        account_user_id_in(&keys).unwrap_or_default(),
    );
    let mut body = json!({ "platform": platform_of(context).await, "profileId": profile_id });
    if let Some(pin) = pin {
        body["pin"] = Value::from(pin);
    }
    if let Some(name) = device_name.map(str::trim).filter(|name| !name.is_empty()) {
        body["deviceName"] = Value::from(name.chars().take(DEVICE_NAME_MAX).collect::<String>());
    }
    let request = client
        .request(HttpMethod::Post, "/api/family/picker/sessions", &[])
        .json(&body);
    let response = match context.host.http.send(request).await {
        Ok(response) => response,
        Err(_) => {
            return Ok(PickOutcome::Refused {
                refusal: ProfileRefusal::Offline,
                locked_until_ms: None,
            });
        }
    };
    let answer: Value = serde_json::from_slice(&response.body).unwrap_or(Value::Null);
    if !response.is_success() {
        let refusal = profile_refusal_of(i64::from(response.status), &answer);
        let locked_until_ms = match &refusal {
            ProfileRefusal::Locked { until } => until.as_deref().and_then(js_date_parse),
            _ => None,
        };
        return Ok(PickOutcome::Refused {
            refusal,
            locked_until_ms,
        });
    }
    // « Ne plus proposer » : retenu seulement une fois le profil ouvert ; absent : rien ne change.
    if let Some(stay) = stay {
        let has_pin = answer["profile"]["hasPin"].as_bool().unwrap_or(false);
        let kept = stay.then(|| PickerStay {
            profile_id: profile_id.to_owned(),
            has_pin,
        });
        let _ = write_choice(context, &server, &account, kept.as_ref()).await;
    }
    let Some(writes) = switch_writes(&keys, &answer)? else {
        return Ok(PickOutcome::Stay);
    };
    let store = &context.services.store;
    for write in writes {
        match write.value {
            Some(value) => store.set(write.key, &value).await.map_err(host_refusal)?,
            None => store.remove(write.key).await.map_err(host_refusal)?,
        }
    }
    // La session relue du stockage : celle du profil (ou du compte), dite à tous.
    crate::session::handle(context, SessionIntent::Restore).await?;
    Ok(PickOutcome::Switched)
}
