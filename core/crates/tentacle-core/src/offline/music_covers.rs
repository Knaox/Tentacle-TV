//! La POCHETTE d'un titre de musique gardé, posée PAR LE MOTEUR à côté de son média
//! (`media/<itemId>/cover.<ext>`, `music_meta.cover_rel`) — le `fetchMusicCover` du TypeScript
//! (`core/musicLibrary.ts`), que le moteur Rust n'avait pas repris : hors ligne, Octave n'avait aucune
//! pochette (vague 4J, J-7). Même fichier, même colonne : aucune forme nouvelle du stockage.
//!
//! Au mieux de bout en bout : une pochette absente n'empêche jamais le titre. Elle se prend au « Garder »
//! (tâche de fond) et, pour les titres gardés AVANT, à la reprise en ligne (`PrepareOffline`) — une passe à
//! la fois, jamais hors ligne, jamais pendant un profil. D'où elle vient :
//! - un chemin du serveur Tentacle (`/api/music/artwork/…`) : par la session du serveur, jeton en en-tête ;
//! - une image du Jellyfin de la session (direct) : par le client Jellyfin de la session ;
//! - une adresse https publique (titre hors bibliothèque) : SANS aucun jeton.

use std::cell::Cell;

use rusqlite::params;

use crate::context::CoreContext;
use crate::host::{HttpMethod, HttpRequest};
use crate::jellyfin::JellyfinRequest;
use crate::offline::engine::files::Volume;
use crate::offline::engine::meta::save_bytes;
use crate::offline::engine::music::art_url::{is_public_art_url, is_session_jellyfin_art};
use crate::offline::engine::music::keys::is_server_path;
use crate::offline::engine::paths::media_file_exists;
use crate::offline::runtime::announce_changed;
use crate::offline::runtime::local::{viewer, with_base};

/// Une pochette au plus (`MAX_TILE_BYTES` du TypeScript).
const MAX_COVER_BYTES: usize = 6 * 1024 * 1024;

thread_local! {
    /// Une passe est en vol : une seule à la fois (les « Garder » rapprochés la rejoignent).
    static RUNNING: Cell<bool> = const { Cell::new(false) };
    /// Une passe a été demandée pendant qu'une autre volait : elle repart à la fin.
    static AGAIN: Cell<bool> = const { Cell::new(false) };
}

/// Le format d'une image d'après ses premiers octets (`imageExt`) ; `None` : pas une image gardable.
pub fn image_ext(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0xff, 0xd8, ..] => Some("jpg"),
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        _ => None,
    }
}

/// Les titres de musique de ce compte dont la pochette manque sur le disque : jamais posée, ou posée puis
/// disparue (`musicMissingCovers`, étendu aux titres en cours de transfert : la pochette part avec le titre).
/// En DIRECT, le plan ne garde pas d'`artwork_path` (une image de Jellyfin n'est pas un chemin du serveur) :
/// l'adresse est alors celle que la fiche gardée montrait (`artworkUrl`), si elle est bien du Jellyfin de la
/// session (`fetch` le revérifie) — le cas du TestFlight de Damien, connexion directe allumée.
fn missing(context: &CoreContext, user_id: &str) -> Vec<(String, String)> {
    with_base(context, |opened| {
        let rows: Vec<(String, String, Option<String>)> = {
            let mut statement = opened
                .engine
                .db()
                .prepare(
                    "SELECT DISTINCT m.item_id, COALESCE(m.artwork_path, json_extract(m.track_json, '$.artworkUrl')), m.cover_rel
                     FROM music_meta m
                     JOIN files f ON f.item_id = m.item_id AND f.status IN ('complete','downloading','queued','paused')
                     JOIN claims c ON c.file_id = f.id AND c.jellyfin_user_id = ?1
                     WHERE COALESCE(m.artwork_path, json_extract(m.track_json, '$.artworkUrl')) IS NOT NULL
                     ORDER BY m.updated_at DESC",
                )
                .map_err(|_| crate::door::Refusal("offline_store"))?;
            let mapped = statement
                .query_map(params![user_id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                .map_err(|_| crate::door::Refusal("offline_store"))?;
            mapped.filter_map(Result::ok).collect()
        };
        Ok(rows
            .into_iter()
            .filter(|(_, _, rel)| rel.as_deref().is_none_or(|rel| !media_file_exists(&opened.volume, rel)))
            .map(|(item, artwork, _)| (item, artwork))
            .collect())
    })
    .unwrap_or_default()
}

/// Les octets de la pochette, par la route que son adresse permet ; `None` sinon.
async fn fetch(context: &CoreContext, artwork: &str) -> Option<Vec<u8>> {
    let body = if is_server_path(artwork) {
        let server = context.tentacle().ok()?;
        let request = server.request(HttpMethod::Get, artwork, &[]);
        let response = context.host.http.send(request).await.ok()?;
        response.is_success().then_some(response.body)?
    } else if is_public_art_url(artwork) {
        let response = context.host.http.send(HttpRequest::get(artwork)).await.ok()?;
        response.is_success().then_some(response.body)?
    } else {
        let jellyfin = context.jellyfin().ok()?;
        let base = jellyfin.access().base_url.clone();
        if !is_session_jellyfin_art(artwork, &base) {
            return None;
        }
        let rest = artwork.strip_prefix(base.trim_end_matches('/'))?;
        let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
        let request = query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .fold(JellyfinRequest::get(path), |request, (name, value)| {
                request.query(name, value)
            });
        jellyfin.send(request).await.ok()?.body
    };
    (!body.is_empty() && body.len() <= MAX_COVER_BYTES).then_some(body)
}

/// Pose la pochette d'UN titre ; `true` si elle est maintenant sur le disque.
async fn take(context: &CoreContext, volume: &Volume, item_id: &str, artwork: &str) -> bool {
    let Some(bytes) = fetch(context, artwork).await else {
        return false;
    };
    let Some(ext) = image_ext(&bytes) else {
        return false;
    };
    let rel = format!("media/{item_id}/cover.{ext}");
    if !save_bytes(volume, &rel, &bytes) {
        return false;
    }
    with_base(context, |opened| {
        let _ = opened.engine.db().execute(
            "UPDATE music_meta SET cover_rel = ?1 WHERE item_id = ?2",
            params![rel, item_id],
        );
        Ok(())
    })
    .is_ok()
}

/// Le compte qui peut prendre des pochettes : en ligne, celui de l'appareil (jamais un profil).
fn able(context: &CoreContext) -> Option<String> {
    if crate::connectivity::offline_now(context) {
        return None;
    }
    viewer(context).ok().flatten()
}

/// Une passe : chaque pochette qui manque, une à la fois ; s'arrête au hors ligne. Rend le nombre posé.
pub async fn complete_missing(context: &CoreContext) -> usize {
    if RUNNING.replace(true) {
        AGAIN.set(true);
        return 0;
    }
    let mut taken = 0;
    loop {
        AGAIN.set(false);
        let Some(user_id) = able(context) else { break };
        let Ok(volume) = with_base(context, |opened| Ok(opened.volume.clone())) else {
            break;
        };
        for (item_id, artwork) in missing(context, &user_id) {
            if able(context).is_none() {
                break;
            }
            if take(context, &volume, &item_id, &artwork).await {
                taken += 1;
            }
        }
        if !AGAIN.get() {
            break;
        }
    }
    RUNNING.set(false);
    if taken > 0 {
        // « Sur cet appareil » et Octave hors ligne relisent : leurs pochettes sont là.
        announce_changed(context);
    }
    taken
}

/// Lance une passe en tâche de fond (après un « Garder », à la reprise en ligne).
pub fn spawn(context: &CoreContext) {
    let task = context.clone();
    context.tasks.spawn(async move {
        complete_missing(&task).await;
    });
}

#[cfg(test)]
mod tests {
    use super::image_ext;

    #[test]
    fn le_format_se_lit_dans_les_premiers_octets() {
        assert_eq!(image_ext(&[0xff, 0xd8, 0xff, 0xe0]), Some("jpg"));
        assert_eq!(image_ext(b"\x89PNG\r\n\x1a\n"), Some("png"));
        assert_eq!(image_ext(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(image_ext(b"<html>"), None);
        assert_eq!(image_ext(&[]), None);
    }
}
