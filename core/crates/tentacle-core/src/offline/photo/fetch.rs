//! Les octets d'une photo, demandés à Jellyfin par la route de la SESSION (direct ou relais, jeton en
//! en-tête, jamais dans une adresse) et rangés sous `meta/` — au mieux : un échec rend `false`.

use serde_json::Value;

use crate::jellyfin::{JellyfinClient, JellyfinRequest};
use crate::offline::engine::files::Volume;
use crate::offline::engine::meta::save_bytes;
use crate::offline::engine::paths::media_file_exists;

/// Une image ou une fiche au plus (8 Mio, `kMaxJsonBytes` de la référence).
const MAX_BYTES: usize = 8 * 1024 * 1024;

/// Les octets d'une réponse de succès, non vide et bornée.
pub async fn bytes(jellyfin: &JellyfinClient, request: JellyfinRequest) -> Option<Vec<u8>> {
    let response = jellyfin.send(request).await.ok()?;
    (!response.body.is_empty() && response.body.len() <= MAX_BYTES).then_some(response.body)
}

/// Une fiche JSON (un objet), rangée telle que Jellyfin l'a rendue ; rend sa valeur.
pub async fn json_to(jellyfin: &JellyfinClient, request: JellyfinRequest, volume: &Volume, rel: &str) -> Option<Value> {
    let body = bytes(jellyfin, request).await?;
    let value: Value = serde_json::from_slice(&body).ok().filter(Value::is_object)?;
    save_bytes(volume, rel, &body).then_some(value)
}

/// Une image, rangée sous `rel` — sautée si elle y est déjà (`keep`), ou si Jellyfin n'en a pas.
pub async fn image_to(
    jellyfin: &JellyfinClient,
    request: JellyfinRequest,
    volume: &Volume,
    rel: &str,
    keep: bool,
) -> bool {
    if keep && media_file_exists(volume, rel) {
        return true;
    }
    match bytes(jellyfin, request).await {
        Some(body) => save_bytes(volume, rel, &body),
        None => false,
    }
}

/// `GET /Items/<id>/Images/<kind>?…` (une image du titre, de sa série, d'une personne).
pub fn image_request(owner: &str, kind: &str, bound: (&str, &str), format: &str) -> JellyfinRequest {
    JellyfinRequest::get(format!("/Items/{owner}/Images/{kind}"))
        .query(bound.0, bound.1)
        .query("quality", "90")
        .query("format", format)
}
