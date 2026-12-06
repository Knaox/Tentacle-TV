//! Les préférences du compte GARDÉES SUR L'APPAREIL — le dernier recours
//! (décision de Damien, N5) : relié à un serveur Tentacle, c'est lui qui les
//! garde ; sans serveur, Jellyfin (`DisplayPreferences`) ; et quand Jellyfin
//! REFUSE de les garder (un compte à qui il interdit le rangement, une route
//! qu'il n'a pas), l'appareil les garde, par le stockage de l'hôte.
//!
//! Une copie d'appareil d'un document fait foi tant qu'elle existe : elle dit
//! que Jellyfin a refusé la dernière écriture. Une écriture que Jellyfin
//! accepte ensuite la retire — le document revit chez lui, et suit le compte.
//!
//! Clé de l'app : `tentacle_account_prefs` = `{ v: 1, accounts: { "<serveur>:<compte>": { "<document>": valeur } } }`.
//! Rien de secret : ce sont des préférences (aucun jeton, aucun code).

use serde_json::{Map, Value, json};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinError;

/// La clé du stockage de l'app. Elle ne se renomme jamais.
pub const DEVICE_PREFS_KEY: &str = "tentacle_account_prefs";
const VERSION: u64 = 1;

/// Jellyfin a-t-il REFUSÉ de garder les préférences (et non : il est
/// injoignable, il redémarre, ou la session est morte) ? Seul ce refus-là
/// mène à l'appareil : un compte à qui il l'interdit (403), une route qu'il
/// n'a pas (404, 405, 501), un corps qu'il rejette (400).
pub fn jellyfin_declines(error: JellyfinError) -> bool {
    matches!(
        error,
        JellyfinError::Forbidden | JellyfinError::NotFound | JellyfinError::Status(400 | 405 | 501)
    )
}

/// Le compte de la session, tel que l'appareil le range : son serveur (son
/// identifiant, sinon son adresse) et son identifiant, sans casse ni tirets.
pub(crate) fn account_key(context: &CoreContext) -> Result<String, Refusal> {
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let view = session.view();
    let server = view.server_id.unwrap_or(view.server_url);
    let tidy = |text: &str| text.to_lowercase().replace('-', "");
    Ok(format!("{}:{}", tidy(&server), tidy(&view.user_id)))
}

async fn load(context: &CoreContext) -> Map<String, Value> {
    let stored: Option<Value> = context.services.store.get_json(DEVICE_PREFS_KEY).await.ok().flatten();
    stored
        .filter(|document| document.get("v").and_then(Value::as_u64) == Some(VERSION))
        .and_then(|document| document.get("accounts").and_then(Value::as_object).cloned())
        .unwrap_or_default()
}

/// Le document de ce compte gardé sur l'appareil, s'il y en a un.
pub async fn device_pref(context: &CoreContext, name: &str) -> Result<Option<Value>, Refusal> {
    let account = account_key(context)?;
    Ok(load(context)
        .await
        .get(&account)
        .and_then(|documents| documents.get(name))
        .cloned())
}

/// Garde (`Some`) ou retire (`None`) le document de ce compte sur l'appareil.
pub async fn set_device_pref(context: &CoreContext, name: &str, value: Option<&Value>) -> Result<(), Refusal> {
    let account = account_key(context)?;
    let mut accounts = load(context).await;
    let mut documents = accounts
        .get(&account)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let changed = match value {
        Some(value) => documents.insert(name.to_owned(), value.clone()).as_ref() != Some(value),
        None => documents.remove(name).is_some(),
    };
    if !changed {
        return Ok(());
    }
    if documents.is_empty() {
        accounts.remove(&account);
    } else {
        accounts.insert(account, Value::Object(documents));
    }
    let stored = json!({ "v": VERSION, "accounts": accounts });
    context
        .services
        .store
        .set_json(DEVICE_PREFS_KEY, &stored)
        .await
        .map_err(|_| Refusal("accounts_device_prefs_unavailable"))
}
