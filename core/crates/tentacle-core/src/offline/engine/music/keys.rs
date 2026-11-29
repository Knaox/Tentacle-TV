//! Les IDENTIFIANTS d'un titre de musique gardé et les chemins du serveur
//! Tentacle — portage de `musicItemId` et `isServerPath` (`core/musicKeep.ts`).
//!
//! L'identifiant d'item NOMME DES FICHIERS (`media/<id>/…`) : il ne bouge pas
//! d'un octet, d'une version à l'autre ni d'un moteur à l'autre. Les longueurs
//! se comptent comme en JavaScript, en unités UTF-16.

/// Graines des quatre FNV-1a 32 bits de l'empreinte — figées.
const DIGEST_SEEDS: [u32; 4] = [0x811c_9dc5, 0x0100_0193, 0x9e37_79b9, 0x85eb_ca6b];
const FNV_PRIME: u32 = 0x0100_0193;

/// Un chemin du serveur ne dépasse pas 600 unités.
const MAX_SERVER_PATH: usize = 600;

/// `value.length` de JavaScript.
pub fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

/// Empreinte de 128 bits (quatre FNV-1a 32 bits de graines différentes) sur
/// les UNITÉS UTF-16 de la chaîne, comme `charCodeAt` : l'identifiant DISQUE
/// d'un titre hors bibliothèque.
fn digest(value: &str) -> String {
    DIGEST_SEEDS
        .iter()
        .map(|seed| {
            let hash = value
                .encode_utf16()
                .fold(*seed, |hash, unit| (hash ^ u32::from(unit)).wrapping_mul(FNV_PRIME));
            format!("{hash:08x}")
        })
        .collect()
}

fn hex_run(value: &str) -> bool {
    value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// `^[0-9a-fA-F]{32}$` ou la forme 8-4-4-4-12.
fn is_jellyfin_id(value: &str) -> bool {
    if value.len() == 32 {
        return hex_run(value);
    }
    let groups: Vec<&str> = value.split('-').collect();
    groups.len() == 5
        && groups
            .iter()
            .zip([8, 4, 4, 4, 12])
            .all(|(group, len)| group.len() == len && hex_run(group))
}

/// L'identifiant d'item (dossier, ligne de `files`) d'un titre : l'identifiant
/// Jellyfin pour la bibliothèque (sans tirets, en minuscules),
/// `ext-<empreinte>` hors bibliothèque ; `None` pour une clé qui ne tient pas.
pub fn music_item_id(track_key: &str) -> Option<String> {
    if let Some(id) = track_key.strip_prefix("jf:") {
        return is_jellyfin_id(id).then(|| id.replace('-', "").to_ascii_lowercase());
    }
    let length = utf16_len(track_key);
    (track_key.starts_with("ext:") && length > 6 && length <= 400).then(|| format!("ext-{}", digest(track_key)))
}

/// `[A-Za-z0-9_\-./%]` : la route.
fn route_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'/' | b'%')
}

/// `[A-Za-z0-9_\-.=&%+*]` : la requête — ce que `URLSearchParams` écrit sans
/// l'encoder (`+` pour un espace, `*`) compris.
fn query_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'=' | b'&' | b'%' | b'+' | b'*')
}

/// `^/api/[route]+(\?[requête]*)?$`.
fn has_server_path_shape(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("/api/") else {
        return false;
    };
    let (route, query) = match rest.split_once('?') {
        Some((route, query)) => (route, Some(query)),
        None => (rest, None),
    };
    !route.is_empty() && route.bytes().all(route_byte) && query.is_none_or(|query| query.bytes().all(query_byte))
}

/// Le chemin est-il bien un chemin du serveur Tentacle (le jeton y part) ?
/// `/api/…`, sans `..`, sans `//`, sans schéma ni hôte.
pub fn is_server_path(path: &str) -> bool {
    utf16_len(path) <= MAX_SERVER_PATH && has_server_path_shape(path) && !path.contains("..") && !path.contains("//")
}

/// Le fichier d'un titre de la BIBLIOTHÈQUE tiré de Jellyfin en direct :
/// exactement `/Items/<id>/Download`, l'identifiant de SA clé (`jf:<id>`, tel
/// quel ou normalisé) — rien d'autre n'y passe.
pub fn is_library_download_path(path: &str, track_key: &str) -> bool {
    let (Some(raw), Some(id)) = (track_key.strip_prefix("jf:"), music_item_id(track_key)) else {
        return false;
    };
    path == format!("/Items/{id}/Download") || path == format!("/Items/{raw}/Download")
}

/// Un `source_path` qui se tire de Jellyfin en direct (et non d'une route du serveur).
pub fn is_items_download_path(path: &str) -> bool {
    path.starts_with("/Items/") && path.ends_with("/Download") && !path.contains("..")
}
