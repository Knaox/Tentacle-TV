//! LA COPIE DE L'APPAREIL des langues par bibliothèque (retours du 05/12, demande 3) : ce qu'il
//! faut pour ouvrir « Langues et sous-titres » et lire un titre gardé SANS serveur, par compte —
//! la photo des préférences du serveur (avec leur date s'il la donne), les bibliothèques de vidéos
//! (id, nom), les langues retenues par contenu, et la file des gestes faits sans serveur.
//!
//! Clé de l'app : `tentacle_track_prefs` = `{ v: 1, accounts: { "<serveur>:<compte>": { … } } }`.
//! Rien de secret : des codes de langue et des identifiants. Une écriture à la fois (le verrou
//! des préférences du compte) : lire puis réécrire la copie ne s'entrelace pas.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::TrackLibrary;
use super::pick::ItemTrackPref;
use super::queue::{PendingPref, ServerPref};
use crate::accounts::device_prefs::account_key;
use crate::accounts::prefs_lock::pref_write_turn;
use crate::context::CoreContext;
use crate::door::Refusal;

/// La clé du stockage de l'app. Elle ne se renomme jamais.
pub const TRACK_PREFS_KEY: &str = "tentacle_track_prefs";
const VERSION: u64 = 1;
/// Les langues par contenu gardées : les plus récentes (la borne du serveur et du web).
pub const ITEM_PREFS_MAX: usize = 200;

/// La copie d'un compte. ⚠️ Rangée sur l'appareil : les noms ne changent pas.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountCopy {
    #[serde(default)]
    pub photo: Vec<ServerPref>,
    /// Quand la photo a été prise (ms, horloge de l'appareil).
    #[serde(default)]
    pub photo_at: Option<i64>,
    #[serde(default)]
    pub libraries: Vec<TrackLibrary>,
    #[serde(default)]
    pub items: Vec<ItemTrackPref>,
    #[serde(default)]
    pub pending: Vec<PendingPref>,
}

#[derive(Default, Serialize, Deserialize)]
struct Stored {
    v: u64,
    #[serde(default)]
    accounts: BTreeMap<String, AccountCopy>,
}

async fn load_all(context: &CoreContext) -> Stored {
    let stored: Option<Stored> = context.services.store.get_json(TRACK_PREFS_KEY).await.ok().flatten();
    stored.filter(|stored| stored.v == VERSION).unwrap_or_default()
}

/// La copie du compte de la session (vide s'il n'en a pas).
pub async fn load(context: &CoreContext) -> Result<AccountCopy, Refusal> {
    let account = account_key(context)?;
    Ok(load_all(context).await.accounts.remove(&account).unwrap_or_default())
}

/// Change la copie du compte de la session ; rend la copie écrite.
pub async fn update(context: &CoreContext, change: impl FnOnce(&mut AccountCopy)) -> Result<AccountCopy, Refusal> {
    let account = account_key(context)?;
    let _turn = pref_write_turn(context).await;
    let mut all = load_all(context).await;
    all.v = VERSION;
    let copy = all.accounts.entry(account).or_default();
    change(copy);
    let written = copy.clone();
    context
        .services
        .store
        .set_json(TRACK_PREFS_KEY, &all)
        .await
        .map_err(|_| Refusal("accounts_track_prefs_unavailable"))?;
    Ok(written)
}

/// Garde la photo du serveur (sans toucher aux gestes en attente : ils priment).
pub async fn keep_photo(context: &CoreContext, photo: Vec<ServerPref>) -> Result<AccountCopy, Refusal> {
    let now = context.now_ms();
    update(context, move |copy| {
        copy.photo = photo;
        copy.photo_at = Some(now);
    })
    .await
}
