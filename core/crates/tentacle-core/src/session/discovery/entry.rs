//! PAR OÙ COMMENCE LA CONNEXION — l'écran de connexion demande au moteur quoi
//! montrer d'abord, au lieu de le deviner :
//!
//! - un serveur Tentacle est déjà réglé (le web : c'est la page ; le bureau :
//!   choisi avant) → sa connexion, `serverUrl` donné ;
//! - sinon → le champ « Jellyfin ou Tentacle » (`identify`), avec les serveurs
//!   que l'appareil connaît (`discover`) ;
//! - `directOffered` : la connexion directe à Jellyfin existe ici (jamais le web) ;
//! - `start` : le premier écran, d'après la session qu'on vient de quitter (`entry_start`, H-13).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::entry_start::{EntryFacts, EntryStart, KnownJellyfin, entry_start};
use super::identify::direct_offered_here;
use crate::accounts::direct::{DirectAccountsIntent, DirectLaunch, handle_direct};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::store;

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
    /// Le premier écran à montrer (H-13).
    pub start: EntryStart,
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
    // Les comptes directs de l'appareil, là où le direct existe : « Qui regarde ? », ou le compte à
    // reconnecter. Illisibles : comme s'il n'y en avait pas.
    let (picker, reconnect) = if direct_offered {
        match handle_direct(context, DirectAccountsIntent::DirectState, None).await {
            Ok(state) => {
                let known = state.reconnect.map(|prompt| {
                    let server = state
                        .servers
                        .iter()
                        .find(|server| server.server_url == prompt.server_url);
                    KnownJellyfin {
                        name: server.and_then(|server| server.name.clone()),
                        version: server.and_then(|server| server.version.clone()),
                        url: prompt.server_url,
                    }
                });
                (state.launch == DirectLaunch::Picker, known)
            }
            Err(_) => (false, None),
        }
    } else {
        (false, None)
    };
    let last_mode = store::last_mode(context).await.map_err(|error| Refusal(error.code()))?;
    let start = entry_start(EntryFacts {
        direct_offered,
        picker,
        server_url: server_url.clone(),
        reconnect,
        last_mode,
    });
    Ok(Entry {
        server_url,
        direct_offered,
        start,
    })
}
