//! LES AJOUTS EN DIRECT — ce qu'un évènement de Jellyfin fait rafraîchir.
//! Portage à l'identique de la règle de `relayLibraryChanged` et
//! `relayUserDataChanged` (`apps/backend/src/services/jellyfinUserEvents.ts`),
//! et de la table `CAROUSEL_KEYS` (`packages/api-client/src/hooks/useHomeWebSocket.ts`).
//!
//! Jellyfin n'envoie `LibraryChanged` et `UserDataChanged` qu'aux sockets d'un
//! COMPTE. Avec un serveur Tentacle, c'est lui qui les relaie (`home:update`) ;
//! en direct, le cœur tient la socket du compte et applique la même règle.
//! Deux évènements du même genre à moins de deux secondes n'en font qu'un.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

pub const DUPLICATE_MS: i64 = 2_000;

/// Ce que le relais retient : l'heure (ms) du dernier évènement relayé, pour
/// la bibliothèque et pour chaque compte.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct LiveRelayState {
    #[ts(type = "number")]
    pub last_library_at: i64,
    #[ts(type = "{ [key in string]: number }")]
    pub last_user_data_at: BTreeMap<String, i64>,
}

/// Les rangées (`CarouselId`) qu'un changement de bibliothèque rafraîchit.
pub const LIBRARY_CHANGED_CAROUSELS: [&str; 1] = ["recently_added"];
/// Les rangées qu'un changement des données d'un compte rafraîchit.
pub const USER_DATA_CHANGED_CAROUSELS: [&str; 4] = ["watched", "watchlist", "favorites", "continue_watching"];

/// `LibraryChanged` : les rangées à rafraîchir (pour tous), ou rien si un
/// évènement vient d'être relayé.
pub fn relay_library_changed(state: &mut LiveRelayState, now: i64) -> &'static [&'static str] {
    if now - state.last_library_at < DUPLICATE_MS {
        return &[];
    }
    state.last_library_at = now;
    &LIBRARY_CHANGED_CAROUSELS
}

/// `UserDataChanged` : le compte concerné et ses rangées à rafraîchir ; rien
/// sans compte lisible, ni si un évènement de ce compte vient d'être relayé.
pub fn relay_user_data_changed(
    state: &mut LiveRelayState,
    data: &Value,
    now: i64,
) -> Option<(String, &'static [&'static str])> {
    let user_id = data.get("UserId").and_then(Value::as_str).filter(|id| !id.is_empty())?;
    if now - state.last_user_data_at.get(user_id).copied().unwrap_or(0) < DUPLICATE_MS {
        return None;
    }
    state.last_user_data_at.insert(user_id.to_owned(), now);
    Some((user_id.to_owned(), &USER_DATA_CHANGED_CAROUSELS))
}

/// Les clés de cache (TanStack Query) qu'une rangée à rafraîchir invalide ;
/// une rangée inconnue (une extension) : sa propre clé.
pub fn carousel_query_keys(carousel: &str) -> Vec<Vec<String>> {
    let keys: &[&str] = match carousel {
        "continue_watching" => &["resume-items", "next-up"],
        // Les bibliothèques aussi : leur décompte dit si l'accueil est vide.
        "recently_added" => &["latest-items", "libraries"],
        "next_up" => &["next-up"],
        "trending" | "featured" => &["featured"],
        "watchlist" => &["watchlist", "watchlist-series-ids", "watchlist-pending"],
        "favorites" => &["favorites", "favorite-series-ids"],
        "watched" => &["watched-items"],
        "notifications" => &["notifications"],
        other => return vec![vec![other.to_owned()]],
    };
    keys.iter().map(|key| vec![(*key).to_owned()]).collect()
}
