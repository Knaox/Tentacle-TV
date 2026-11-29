//! Ce que l'interface montre de la musique gardée, ce qui s'écoute sans
//! réseau, l'attente du serveur, l'ordre de « Sur cet appareil » —
//! `keepRules.ts`, `trackState.ts`, `offlineSwitchRule.ts`,
//! `offlinePlayback.ts`, `serverPacing.ts`, `deviceCollectionOrder.ts`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::kept::{KeptByKey, KeptMusicTrack, track_stage};
use crate::octave::js;
use crate::octave::playability::{PlayabilityBook, is_track_unavailable};
use crate::octave::track::{Track, TrackRef};
use crate::offline::rights::{OfflineKeepRight, OfflineSurfaceInput, offline_surface_of};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct MusicOfflineInputs {
    /// La coquille garde la musique.
    pub native: bool,
    /// Le serveur déclare `offline.music`.
    pub capability: bool,
    pub profile_session: bool,
    /// « granted », « refused », « legacy » ou « unknown ».
    pub keep_right: String,
    /// Le compte a déjà de la musique sur l'appareil.
    pub has_content: bool,
    /// L'extension de musique, si elle sait fournir un titre à garder.
    #[serde(default)]
    pub provider_id: Option<String>,
    /// Ses droits pour ce compte : `keepOffline`, `null` tant qu'on ne sait pas.
    #[serde(default)]
    pub provider_keep: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct MusicOfflineSurface {
    /// Montrer quoi que ce soit : marques, vue « Sur cet appareil », retrait.
    pub visible: bool,
    /// Proposer « Garder hors ligne » pour un titre de la bibliothèque.
    pub library: bool,
    /// … et pour un titre de CETTE extension.
    pub external_from: Option<String>,
}

/// La portée du hors ligne de la MUSIQUE : celle du hors ligne (règle de l'axe 3,
/// `offline::rights::offline_surface_of` — il appartient au COMPTE DE
/// L'APPAREIL), sur une coquille qui garde la musique ; un titre d'extension
/// en plus si l'extension en donne le droit au compte.
pub fn music_offline_surface(input: &MusicOfflineInputs) -> MusicOfflineSurface {
    if !input.native {
        return MusicOfflineSurface::default();
    }
    // Un droit dit autrement que par la liste fermée vaut « accordé », comme la copie d'avant.
    let keep_right = match input.keep_right.as_str() {
        "refused" => OfflineKeepRight::Refused,
        "unknown" => OfflineKeepRight::Unknown,
        "legacy" => OfflineKeepRight::Legacy,
        _ => OfflineKeepRight::Granted,
    };
    let surface = offline_surface_of(&OfflineSurfaceInput {
        profile_session: input.profile_session,
        keep_right,
        engine_can_keep: input.capability,
        has_content: input.has_content,
    });
    MusicOfflineSurface {
        visible: surface.visible,
        library: surface.can_keep,
        external_from: input
            .provider_id
            .clone()
            .filter(|_| surface.can_keep && input.provider_keep == Some(true)),
    }
}

/// Ce titre peut-il être gardé ? Un titre INDISPONIBLE ne se garde jamais.
pub fn can_keep_track(track: &Track, surface: &MusicOfflineSurface, book: &PlayabilityBook) -> bool {
    if is_track_unavailable(track, book) {
        return false;
    }
    if track.truthy("jellyfinId") && track.text("availability") == Some("library") {
        return surface.library;
    }
    let plugin = track
        .field("external")
        .and_then(|external| js::text(external.get("pluginId")));
    surface.external_from.is_some() && plugin == surface.external_from.as_deref()
}

/// L'ÉTAT d'un titre tel que toute rangée le montre : ce qui est SUR
/// l'appareil d'abord, puis l'indisponibilité, puis l'origine.
pub fn track_state(availability: &str, has_jellyfin_id: bool, kept_stage: &str, unavailable: bool) -> &'static str {
    match kept_stage {
        "complete" => "kept",
        "failed" => "keepFailed",
        "none" if unavailable => "unavailable",
        "none" if has_jellyfin_id && availability == "library" => "library",
        "none" => "cloud",
        _ => "keeping",
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineSwitchInputs {
    /// Le hors ligne applicatif existe ici.
    pub desktop: bool,
    /// « checking », « online », « offline-auto » ou « offline-manual ».
    pub state: String,
    pub profile_session: bool,
    /// La porte de la musique gardée (`MusicOfflineSurface.visible`).
    pub surface_visible: bool,
    /// Le compte de l'appareil a au moins un titre gardé en entier.
    pub has_playable: bool,
}

/// Passer hors ligne, en revenir, ou réessayer ; `None` : aucun geste.
pub fn offline_switch_of(input: &OfflineSwitchInputs) -> Option<&'static str> {
    if !input.desktop {
        return None;
    }
    if input.state == "offline-manual" {
        return Some("goOnline");
    }
    if input.profile_session {
        return None;
    }
    if input.state == "offline-auto" {
        return Some("retry");
    }
    (input.state == "online" && input.surface_visible && input.has_playable).then_some("goOffline")
}

/// Ce titre a-t-il sa copie complète sur l'appareil ?
pub fn kept_complete(track_key: &str, by_key: &KeptByKey<'_>) -> bool {
    by_key.get(track_key).is_some_and(|kept| kept.status == "complete")
}

/// En ligne, tout se lit ; hors ligne, la copie gardée seulement.
pub fn playable_now(track_key: &str, offline: bool, by_key: &KeptByKey<'_>) -> bool {
    !offline || kept_complete(track_key, by_key)
}

/// La file à lancer depuis `index` : hors ligne, les titres gardés seulement,
/// et le départ sur le titre touché — ou, s'il n'est pas gardé, le premier
/// gardé qui le suit (puis le premier de la liste). `None` : rien à lire.
pub fn playable_queue(
    tracks: &[TrackRef],
    index: i64,
    offline: bool,
    by_key: &KeptByKey<'_>,
) -> Option<(Vec<TrackRef>, usize)> {
    if !offline {
        if tracks.is_empty() {
            return None;
        }
        let start = index.min(tracks.len() as i64 - 1).max(0) as usize;
        return Some((tracks.to_vec(), start));
    }
    let mut kept: Vec<TrackRef> = Vec::new();
    let mut start: Option<usize> = None;
    for (position, track) in tracks.iter().enumerate() {
        if !kept_complete(track.key(), by_key) {
            continue;
        }
        if start.is_none() && position as i64 >= index {
            start = Some(kept.len());
        }
        kept.push(track.clone());
    }
    (!kept.is_empty()).then(|| (kept, start.unwrap_or(0)))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ServerPacing {
    /// Rien ne transfère, et des titres attendent que le serveur les prépare.
    pub pacing: bool,
    /// Dans combien de temps la suite connue sera prête ; `null` : inconnu.
    #[ts(type = "number | null")]
    pub ready_in_ms: Option<serde_json::Value>,
}

/// « La suite arrive : le serveur prépare les titres à son rythme » — une
/// extension qui prépare un titre à la fois répond 503 + `Retry-After` : ce
/// n'est pas une coupure. L'estimation : la plus lointaine des relances fixées.
pub fn server_pacing_of(tracks: Option<&[KeptMusicTrack]>, now_ms: f64) -> ServerPacing {
    let idle = ServerPacing {
        pacing: false,
        ready_in_ms: None,
    };
    let Some(tracks) = tracks else {
        return idle;
    };
    let mut preparing = false;
    let mut ready_at: Option<f64> = None;
    for track in tracks {
        match track_stage(Some(track)) {
            "transferring" => return idle,
            "preparing" => {}
            _ => continue,
        }
        preparing = true;
        if let Some(at) = track.retry_at
            && at > now_ms
            && ready_at.is_none_or(|known| at > known)
        {
            ready_at = Some(at);
        }
    }
    ServerPacing {
        pacing: preparing,
        ready_in_ms: ready_at.filter(|_| preparing).map(|at| js::number(at - now_ms)),
    }
}

/// « prêt dans ~40 min », « prêt dans ~2 h » : la clé i18n et son nombre.
pub fn ready_in_words(ready_in_ms: f64) -> (&'static str, i64) {
    let minutes = js::js_round(ready_in_ms / 60_000.0).max(1.0);
    if minutes < 60.0 {
        ("transfers.readyInMinutes", minutes as i64)
    } else {
        ("transfers.readyInHours", js::js_round(minutes / 60.0) as i64)
    }
}

/// L'ORDRE des collections de « Sur cet appareil » : « Titres likés » en tête,
/// puis les playlists dans l'ordre de la rubrique en ligne, puis le reste dans
/// l'ordre d'avant. Rend les rangs d'origine, dans l'ordre à montrer.
pub fn order_device_collections(collection_keys: &[String], library_order: &[String]) -> Vec<usize> {
    let mut rank: HashMap<String, i64> = HashMap::new();
    rank.insert("playlist:liked".to_owned(), -1);
    for (index, key) in library_order.iter().enumerate() {
        rank.entry(format!("playlist:{key}")).or_insert(index as i64);
    }
    let mut decorated: Vec<(usize, Option<i64>)> = collection_keys
        .iter()
        .enumerate()
        .map(|(index, key)| (index, rank.get(key).copied()))
        .collect();
    decorated.sort_by(|a, b| match (a.1, b.1) {
        (Some(left), Some(right)) => left.cmp(&right),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.0.cmp(&b.0),
    });
    decorated.into_iter().map(|(index, _)| index).collect()
}
