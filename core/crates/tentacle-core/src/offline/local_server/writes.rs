//! Les ÉCRITURES que le « Jellyfin local » accepte hors ligne (J-5) : « Marquer comme vu / non vu »,
//! le geste d'en ligne (`POST` / `DELETE /Users/{u}/PlayedItems/{id}`), pour un titre GARDÉ ou une
//! saison / série dont l'appareil garde des épisodes. L'état est tenu par l'appareil et le geste
//! rejoint la file (`runtime::watched`) : il part au serveur au retour en ligne, jamais avant.
//! Toute autre écriture reste refusée aussitôt (favori, note, Ma liste : ils exigent le serveur).

use serde_json::json;

use super::{Local, REFUSED};
use crate::context::CoreContext;
use crate::host::{HttpMethod, HttpResponse};
use crate::jellyfin::{JellyfinError, JellyfinRequest};
use crate::offline::runtime::local::writer;
use crate::offline::runtime::watched::{WatchedTarget, set_watched};

/// Deux identifiants de Jellyfin, avec ou sans tirets, en majuscules ou non.
fn same_id(a: &str, b: &str) -> bool {
    let plain = |id: &str| id.replace('-', "").to_ascii_lowercase();
    plain(a) == plain(b)
}

/// Ce que vise le geste, si l'appareil en garde quelque chose.
fn target(local: &Local, item_id: &str) -> Option<WatchedTarget> {
    if local.find(item_id).is_some() {
        return Some(WatchedTarget::Title(item_id.to_owned()));
    }
    let episodes: Vec<String> = local
        .kept
        .iter()
        .filter(|kept| kept.is_episode())
        .filter(|kept| kept.series_id.as_deref() == Some(item_id) || kept.season_id.as_deref() == Some(item_id))
        .map(|kept| kept.item_id.clone())
        .collect();
    (!episodes.is_empty()).then(|| WatchedTarget::Folder {
        id: item_id.to_owned(),
        episodes,
    })
}

/// La réponse de Jellyfin à ce geste (`UserItemDataDto`), réduite à ce que le geste change.
fn user_data(played: bool) -> Vec<u8> {
    let body = json!({
        "Played": played,
        "PlaybackPositionTicks": 0,
        "PlayedPercentage": if played { 100 } else { 0 },
    });
    serde_json::to_vec(&body).unwrap_or_default()
}

/// Une écriture Jellyfin hors ligne : le geste « vu / non vu » d'un titre gardé, sinon le refus.
pub fn serve(context: &CoreContext, request: &JellyfinRequest) -> Result<HttpResponse, JellyfinError> {
    let played = match request.method {
        HttpMethod::Post => true,
        HttpMethod::Delete => false,
        _ => return Err(REFUSED),
    };
    let parts: Vec<&str> = request.path.trim_matches('/').split('/').collect();
    let ["Users", user, "PlayedItems", item_id] = parts.as_slice() else {
        return Err(REFUSED);
    };
    // Le compte de l'appareil seulement : pendant un profil, rien de gardé ne s'écrit.
    let account = writer(context).map_err(|_| REFUSED)?;
    if !same_id(user, &account) {
        return Err(REFUSED);
    }
    let local = super::open(context).ok_or(REFUSED)?;
    let target = target(&local, item_id).ok_or(REFUSED)?;
    set_watched(context, &account, &[target], played).map_err(|_| REFUSED)?;
    Ok(HttpResponse {
        status: 200,
        headers: vec![("Content-Type".to_owned(), "application/json".to_owned())],
        body: user_data(played),
    })
}
