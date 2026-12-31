//! LA SESSION D'UN PROFIL DE LA FAMILLE, sur le mobile — l'app ouverte au nom d'un autre que le
//! compte de l'appareil. Le choix lui-même (« Qui regarde ? », le code PIN, la réponse du serveur)
//! vit dans `family/` ; ici, la session bascule et revient, et c'est le moteur qui écrit ses clés.

use serde_json::Value;

use super::store::{KEY_DEVICE_ID_JF, KEY_TOKEN, KEY_USER};
use super::{SessionEvent, SessionIntent};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::family::picker_door::switch_writes;
use crate::family::profile_session::{
    ACCOUNT_SESSION_KEY, KeyWrite, PROFILE_SESSION_KEY, SessionKeys, profile_marker_in,
};
use crate::family::profile_session_write::return_to_account;
use crate::host::HostError;

fn host_refusal(error: HostError) -> Refusal {
    Refusal(error.code())
}

async fn keys_of(context: &CoreContext) -> Result<SessionKeys, HostError> {
    let store = &context.services.store;
    Ok(SessionKeys {
        token: store.get(KEY_TOKEN).await?,
        user: store.get(KEY_USER).await?,
        account_session: store.get(ACCOUNT_SESSION_KEY).await?,
        profile_session: store.get(PROFILE_SESSION_KEY).await?,
        device_id: store.get(KEY_DEVICE_ID_JF).await?,
    })
}

async fn write(context: &CoreContext, writes: Vec<KeyWrite>) -> Result<(), HostError> {
    let store = &context.services.store;
    for write in writes {
        match write.value {
            Some(value) => store.set(write.key, &value).await?,
            None => store.remove(write.key).await?,
        }
    }
    Ok(())
}

/// La session ouverte est-elle celle d'un profil ? Illisible : non.
pub(crate) async fn in_profile(context: &CoreContext) -> bool {
    let keys = keys_of(context).await;
    keys.is_ok_and(|keys| profile_marker_in(&keys).profile.is_some())
}

/// `session/openProfile` — la réponse du serveur au choix d'un profil devient la session. Faux :
/// c'est son propre profil, déjà ouvert, rien ne bascule.
pub async fn open_profile(context: &CoreContext, picked: &Value) -> Result<bool, Refusal> {
    let keys = keys_of(context).await.map_err(host_refusal)?;
    let Some(writes) = switch_writes(&keys, picked)? else {
        return Ok(false);
    };
    write(context, writes).await.map_err(host_refusal)?;
    Box::pin(super::handle(context, SessionIntent::Restore)).await?;
    Ok(true)
}

/// Le serveur a fermé la session d'un PROFIL (retiré, code changé) : ce n'est pas le compte qui a
/// pris fin. La session redevient la sienne, et « Qui regarde ? » s'impose — jamais une reconnexion
/// par les identifiants, jamais le compte sans son code : c'est dit (`profileEnded`) AVANT que la
/// session du compte ne paraisse. Faux : pas de profil, ou rien à reprendre ; une erreur : le
/// stockage ne se lit pas, rien n'est su.
pub async fn end_profile(context: &CoreContext) -> Result<bool, HostError> {
    let keys = keys_of(context).await?;
    if profile_marker_in(&keys).profile.is_none() {
        return Ok(false);
    }
    let Some(writes) = return_to_account(&keys, None) else {
        return Ok(false);
    };
    write(context, writes).await?;
    crate::family::who::profile_ended(context).await;
    context.events.emit(&Event::Session(SessionEvent::ProfileEnded));
    Ok(Box::pin(super::handle(context, SessionIntent::Restore)).await.is_ok())
}
