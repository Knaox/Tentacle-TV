//! LE COMPTE GARDÉ (`tentacle_user`) ET LE SERVEUR CHOISI — ce que l'app TypeScript du mobile
//! écrivait elle-même dans les clés de la session, et que le moteur est désormais SEUL à écrire :
//!
//! - `setServer` : l'adresse choisie à l'écran du serveur, avant toute connexion ;
//! - `refreshUser` : le compte relu chez Jellyfin (nom, droits, photo) — `refreshStoredUser` ;
//! - `setPhoto` : la photo d'un PROFIL ouvert, dite par « Qui regarde ? » — un jeton de profil ne
//!   peut pas relire son compte.
//!
//! La session ne repart pas pour autant : ni sonde, ni capacités relues. `session/changed` dit
//! qu'il y a du neuf à montrer.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::SessionEvent;
use super::state::{Session, SessionMode, SessionUser};
use super::store::{KEY_SERVER_URL, KEY_USER, remember_mode};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::host::HostError;
use crate::jellyfin::JellyfinRequest;
use crate::net::normalize_base_url;

const KEY_PROFILE: &str = "tentacle_profile_session";

/// Les horodatages que Jellyfin avance au fil des requêtes : ils ne font pas un compte neuf.
const VOLATILE_FIELDS: [&str; 2] = ["LastActivityDate", "LastLoginDate"];

/// Ce qu'une relecture du compte a changé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRefresh {
    /// Le compte gardé a changé : ceux qui l'affichent le relisent.
    pub changed: bool,
    /// Sa photo : la copie locale est à refaire.
    pub photo_changed: bool,
    /// Jellyfin a rendu le compte ENTIER : l'absence de photo qu'il dit est un constat.
    pub confirmed: bool,
}

/// La relecture partie en dernier : la réponse d'une plus ancienne, arrivée en retard, rétablirait
/// l'étiquette d'avant un envoi de photo.
#[derive(Default)]
struct LatestRefresh(u64);

fn host_refusal(error: HostError) -> Refusal {
    Refusal(error.code())
}

/// `session/setServer` — l'adresse du serveur Tentacle, gardée avant toute connexion. Choisi, il est là
/// où l'on revient (`connect/entry`) : sans quoi un lancement ramènerait au Jellyfin direct d'avant.
pub async fn set_server(context: &CoreContext, server_url: &str) -> Result<String, Refusal> {
    let url = normalize_base_url(server_url.trim()).to_owned();
    if url.is_empty() {
        return Err(Refusal("invalid_url"));
    }
    let store = &context.services.store;
    store.set(KEY_SERVER_URL, &url).await.map_err(host_refusal)?;
    remember_mode(context, SessionMode::Server)
        .await
        .map_err(host_refusal)?;
    Ok(url)
}

fn is_whole(user: &Value) -> bool {
    user.get("Policy").is_some_and(Value::is_object) || user.get("Configuration").is_some_and(Value::is_object)
}

/// Ce que devient le compte gardé après une relecture ; `None` : rien à en faire (illisible, un autre
/// compte). Portage de `mergeFreshUser` : une réponse ENTIÈRE remplace l'ancien compte — une photo
/// absente veut dire « retirée » — ; une réponse PARTIELLE (`{Id, Name}`) n'en reprend que le nom.
pub fn merge_fresh_user(stored: &Value, fresh: &Value) -> Option<Value> {
    let id = |user: &Value| user.get("Id").and_then(Value::as_str).map(str::to_owned);
    if id(fresh).is_none_or(|id| id.is_empty()) || id(fresh) != id(stored) {
        return None;
    }
    let mut merged = if is_whole(fresh) { fresh.clone() } else { stored.clone() };
    if is_whole(fresh) {
        // Les droits connus restent si, par exception, la réponse n'en porte pas.
        if !fresh.get("Policy").is_some_and(Value::is_object)
            && let Some(policy) = stored.get("Policy")
        {
            merged["Policy"] = policy.clone();
        }
    } else if let Some(name) = fresh.get("Name").and_then(Value::as_str) {
        merged["Name"] = Value::from(name);
    }
    Some(merged)
}

fn photo_of(user: &Value) -> Option<&str> {
    user.get("PrimaryImageTag").and_then(Value::as_str)
}

fn without_volatile(user: &Value) -> Value {
    let mut copy = user.clone();
    if let Some(fields) = copy.as_object_mut() {
        for field in VOLATILE_FIELDS {
            fields.remove(field);
        }
    }
    copy
}

/// Garde ce compte pour la session en cours, et le dit. Faux : rien n'a changé, rien n'est écrit.
async fn keep(context: &CoreContext, session: &Session, next: Value) -> Result<bool, Refusal> {
    if without_volatile(&next) == without_volatile(&session.user.raw) {
        return Ok(false);
    }
    let user = SessionUser::from_json(next).ok_or(Refusal("internal"))?;
    context
        .services
        .store
        .set_json(KEY_USER, &user.raw)
        .await
        .map_err(host_refusal)?;
    if let Some(view) = context.session.set_user(user) {
        context
            .events
            .emit(&Event::Session(SessionEvent::Changed { session: Some(view) }));
    }
    Ok(true)
}

/// `session/refreshUser` — `GET /Users/Me`, puis le compte gardé. Une panne ou un refus ne change
/// rien, et ne compte pas dans la fin de session.
pub async fn refresh_user(context: &CoreContext) -> Result<UserRefresh, Refusal> {
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let ticket = context.with_state(|latest: &mut LatestRefresh| {
        latest.0 += 1;
        latest.0
    });
    let fresh: Value = context
        .jellyfin()?
        .fetch(JellyfinRequest::get("/Users/Me").telemetry())
        .await?;
    // La session a changé pendant la réponse : elle parle d'un autre.
    let session = context
        .session
        .current()
        .filter(|now| now.user.id == session.user.id)
        .ok_or(Refusal("session_changed"))?;
    if context.read_state(|latest: &LatestRefresh| latest.0) != ticket {
        return Ok(UserRefresh::default());
    }
    let Some(merged) = merge_fresh_user(&session.user.raw, &fresh) else {
        return Ok(UserRefresh::default());
    };
    let photo_changed = photo_of(&merged) != photo_of(&session.user.raw);
    Ok(UserRefresh {
        changed: keep(context, &session, merged).await?,
        photo_changed,
        confirmed: is_whole(&fresh),
    })
}

/// `session/setPhoto` — la photo du compte ouvert (`None` : retirée), reprise par la marque du profil
/// quand c'en est un. Vrai si quelque chose a changé.
pub async fn set_photo(context: &CoreContext, image_tag: Option<&str>) -> Result<bool, Refusal> {
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let tag = image_tag.filter(|tag| !tag.is_empty());
    let mut user = session.user.raw.clone();
    match tag {
        Some(tag) => user["PrimaryImageTag"] = Value::from(tag),
        None => {
            if let Some(fields) = user.as_object_mut() {
                fields.remove("PrimaryImageTag");
            }
        }
    }
    // La marque d'abord : `session/changed` part avec les deux clés à jour.
    let store = &context.services.store;
    let marker = store
        .get_json::<Value>(KEY_PROFILE)
        .await
        .map_err(host_refusal)?
        .filter(|marker| marker.get("id").and_then(Value::as_str) == Some(session.user.id.as_str()));
    let mut marked = false;
    if let Some(mut marker) = marker
        && marker.get("imageTag").and_then(Value::as_str) != tag
    {
        marker["imageTag"] = tag.map_or(Value::Null, Value::from);
        store.set_json(KEY_PROFILE, &marker).await.map_err(host_refusal)?;
        marked = true;
    }
    Ok(keep(context, &session, user).await? || marked)
}
