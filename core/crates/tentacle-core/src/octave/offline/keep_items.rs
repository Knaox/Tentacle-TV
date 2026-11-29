//! Ce qu'un geste « Garder hors ligne » met en file — `music/keepItems.ts` :
//! un titre de la bibliothèque est tiré du chemin que donne le SERVEUR (le
//! plan : l'original, ou l'Allégé audio de l'administration) ; un titre hors
//! bibliothèque, de la route `offline` du contrat `music` de l'extension (elle
//! tient ses droits et répond 503 tant que le fichier se prépare : le moteur
//! réessaie seul). Une règle PURE.
//!
//! ⚠️ `trackJson` : `JSON.stringify` gardait l'ordre des clés du titre, le
//! cœur les range (pas de `preserve_order`) — la fiche n'est jamais relue que
//! par `JSON.parse` (`keptToTrack`) : même titre, autre ordre.

use std::collections::HashMap;

use serde_json::Value;

use crate::octave::extension::MusicProvider;
use crate::octave::js;
use crate::octave::mode::paths::encode_uri_component;
use crate::octave::playability::{PlayabilityBook, is_track_unavailable};
use crate::octave::track::{Track, TrackRef};
use crate::offline::engine::music::keep::OfflineMusicKeepItem;

/// Au plus par demande du plan (comme la route du serveur).
pub const PLAN_BATCH: usize = 200;

/// La route `offline` de l'extension : d'où tirer un titre d'elle. Sans elle, rien d'ailleurs ne se garde.
#[derive(Clone, Debug, PartialEq)]
pub struct ExternalKeepRoute {
    pub plugin_id: String,
    /// La route déclarée (`/offline`), relative à l'extension.
    pub route: String,
}

impl ExternalKeepRoute {
    /// `externalKeepPath` : l'extension et sa route `offline`, si elle en déclare une.
    pub fn of(provider: Option<&MusicProvider>) -> Option<Self> {
        let provider = provider?;
        let route = provider.music.get("offline").and_then(Value::as_str)?;
        (!route.is_empty()).then(|| Self {
            plugin_id: provider.plugin_id.clone(),
            route: route.to_owned(),
        })
    }

    /// Le chemin d'un titre de CETTE extension (`musicRouteUrl`) ; `None` : il ne se garde pas.
    pub fn path_of(&self, track: &Track) -> Option<String> {
        let external = track.field("external").filter(|external| js::truthy(Some(external)))?;
        if js::text(external.get("pluginId")) != Some(self.plugin_id.as_str()) {
            return None;
        }
        // `encodeURIComponent(String(id))` : l'identifiant d'une extension est un texte.
        let id = match external.get("id") {
            Some(Value::String(id)) => id.clone(),
            Some(other) => other.to_string(),
            None => "undefined".to_owned(),
        };
        Some(format!(
            "/api/plugins/{}{}/{}",
            encode_uri_component(&self.plugin_id),
            self.route,
            encode_uri_component(&id)
        ))
    }
}

/// Un chemin du serveur Tentacle seulement : la pochette se garde avec le jeton, qui ne sort jamais vers un autre hôte.
fn server_artwork(url: Option<&str>) -> Option<String> {
    url.filter(|url| url.starts_with("/api/") && !url.contains("//"))
        .map(str::to_owned)
}

/// `/[?&](api_key|apikey|token)=/i`.
fn carries_secret(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    ["?", "&"].iter().any(|lead| {
        ["api_key=", "apikey=", "token="]
            .iter()
            .any(|name| lower.contains(&format!("{lead}{name}")))
    })
}

/// La pochette https d'un titre HORS bibliothèque : gardée aussi, demandée SANS aucun jeton.
fn public_artwork(url: Option<&str>) -> Option<String> {
    url.filter(|url| url.starts_with("https://") && js::utf16_len(url) <= 600 && !carries_secret(url))
        .map(str::to_owned)
}

fn integer_of(track: &Track, name: &str) -> Option<i64> {
    js::present(track.field(name)).and_then(Value::as_f64).map(|n| n as i64)
}

/// `track.artists.map((a) => a.name).join(", ") || null`.
fn artists_of(track: &Track) -> Option<String> {
    let names: Vec<String> = track
        .field("artists")
        .and_then(Value::as_array)
        .map(|artists| {
            artists
                .iter()
                .map(|artist| match artist.get("name") {
                    Some(Value::String(name)) => name.clone(),
                    None | Some(Value::Null) => String::new(),
                    Some(other) => other.to_string(),
                })
                .collect()
        })
        .unwrap_or_default();
    let joined = names.join(", ");
    (!joined.is_empty()).then_some(joined)
}

/// La clé de l'album : `jf:<id>` quand Jellyfin le connaît, sinon son MBID, sinon son titre.
fn album_key_of(album: &Value) -> Option<String> {
    if let Some(id) = js::text(album.get("jellyfinId")).filter(|id| !id.is_empty()) {
        return Some(format!("jf:{id}"));
    }
    js::text(js::present(album.get("mbid")).or(album.get("title"))).map(str::to_owned)
}

fn base_item(track: &Track, artwork: Option<String>) -> OfflineMusicKeepItem {
    let album = js::present(track.field("album")).filter(|album| album.is_object());
    OfflineMusicKeepItem {
        track_key: track.key().to_owned(),
        origin: String::new(),
        source_path: String::new(),
        variant: "original".to_owned(),
        preset: None,
        container_ext: "audio".to_owned(),
        expected_size: None,
        estimated_size: None,
        title: track.text("title").unwrap_or_default().to_owned(),
        artist: artists_of(track),
        album: album.and_then(|album| js::text(album.get("title"))).map(str::to_owned),
        album_key: album.and_then(album_key_of),
        disc_number: integer_of(track, "discNumber"),
        track_number: integer_of(track, "trackNumber"),
        duration_ms: integer_of(track, "durationMs"),
        artwork_path: artwork,
        track_json: serde_json::to_string(&track.0).unwrap_or_default(),
    }
}

fn library_item(track: &Track, plan: &Value) -> OfflineMusicKeepItem {
    let artwork = server_artwork(track.text("artworkUrl"));
    let text = |name: &str| js::text(plan.get(name)).map(str::to_owned);
    let size = |name: &str| js::present(plan.get(name)).and_then(Value::as_f64).map(|n| n as i64);
    OfflineMusicKeepItem {
        origin: "library".to_owned(),
        source_path: text("path").unwrap_or_default(),
        variant: text("variant").unwrap_or_default(),
        preset: text("preset"),
        container_ext: text("container").unwrap_or_default(),
        expected_size: size("expectedSize"),
        estimated_size: size("estimatedSize"),
        ..base_item(track, artwork)
    }
}

/// L'estimation d'un titre d'ailleurs (sa taille n'est connue qu'à la réponse) : ~256 kb/s, 4 min par défaut.
fn external_estimate(track: &Track) -> i64 {
    let duration_ms = js::present(track.field("durationMs"))
        .and_then(Value::as_f64)
        .unwrap_or(240_000.0);
    ((duration_ms / 1000.0) * 32_000.0 * 1.1).ceil() as i64
}

fn external_item(track: &Track, source_path: String) -> OfflineMusicKeepItem {
    let url = track.text("artworkUrl");
    let artwork = server_artwork(url).or_else(|| public_artwork(url));
    OfflineMusicKeepItem {
        origin: "external".to_owned(),
        source_path,
        estimated_size: Some(external_estimate(track)),
        ..base_item(track, artwork)
    }
}

fn is_library(track: &Track) -> bool {
    track.truthy("jellyfinId") && track.text("availability") == Some("library")
}

/// L'identifiant tel que le plan le rend (sans tirets, en minuscules).
pub fn plan_id(jellyfin_id: &str) -> String {
    jellyfin_id.replace('-', "").to_lowercase()
}

/// Les identifiants Jellyfin à demander au plan du serveur.
pub fn library_ids_of(tracks: &[TrackRef]) -> Vec<String> {
    tracks
        .iter()
        .filter(|track| is_library(track))
        .filter_map(|track| track.text("jellyfinId").map(str::to_owned))
        .collect()
}

/// Les plans rendus par le serveur (`tracks` de chaque réponse), par identifiant.
pub fn plans_by_id(responses: &[Value]) -> HashMap<String, Value> {
    let mut plans = HashMap::new();
    for response in responses {
        for plan in response.get("tracks").and_then(Value::as_array).into_iter().flatten() {
            if let Some(id) = js::text(plan.get("id")) {
                plans.insert(id.to_owned(), plan.clone());
            }
        }
    }
    plans
}

/// Le lot à mettre en file : un titre de la bibliothèque sans plan (refusé par le serveur) ne part pas.
pub fn keep_items_for(
    tracks: &[TrackRef],
    plans: &HashMap<String, Value>,
    external: Option<&ExternalKeepRoute>,
    book: &PlayabilityBook,
) -> Vec<OfflineMusicKeepItem> {
    let mut items = Vec::new();
    for track in tracks {
        // Un titre indisponible ne part jamais : aucune erreur de transfert à cause de lui.
        if is_track_unavailable(track, book) {
            continue;
        }
        if track.text("availability") == Some("library") {
            let plan = track
                .text("jellyfinId")
                .filter(|id| !id.is_empty())
                .and_then(|id| plans.get(&plan_id(id)));
            if let Some(plan) = plan {
                items.push(library_item(track, plan));
            }
            continue;
        }
        if let Some(path) = external.and_then(|route| route.path_of(track)) {
            items.push(external_item(track, path));
        }
    }
    items
}
