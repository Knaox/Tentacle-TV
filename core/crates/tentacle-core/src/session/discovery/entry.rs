//! PAR OÙ COMMENCE LA CONNEXION — l'écran de connexion demande au moteur quoi
//! montrer d'abord, au lieu de le deviner :
//!
//! - un serveur Tentacle est déjà réglé (le web : c'est la page ; le bureau :
//!   choisi avant) → sa connexion, `serverUrl` donné ;
//! - sinon → le champ « Jellyfin ou Tentacle » (`identify`), avec les serveurs
//!   que l'appareil connaît (`discover`) ;
//! - `directOffered` : la connexion directe à Jellyfin existe ici (jamais le web).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::identify::direct_offered_here;
use crate::context::CoreContext;
use crate::door::Refusal;

/// La clé où l'app garde l'adresse du serveur Tentacle (`session::store`).
const KEY_SERVER_URL: &str = "tentacle_server_url";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectEntry")]
pub struct Entry {
    /// Le serveur Tentacle déjà réglé : montrer sa connexion.
    pub server_url: Option<String>,
    /// La connexion directe à Jellyfin existe ici.
    pub direct_offered: bool,
}

/// `connect/entry`.
pub async fn entry(context: &CoreContext) -> Result<Entry, Refusal> {
    let server_url = context
        .services
        .store
        .get(KEY_SERVER_URL)
        .await
        .map_err(|error| Refusal(error.code()))?
        .filter(|url| !url.trim().is_empty());
    // Le web n'a jamais d'adresse à choisir : son serveur est celui de la page.
    let direct_offered = direct_offered_here(context).await;
    Ok(Entry {
        server_url,
        direct_offered,
    })
}
