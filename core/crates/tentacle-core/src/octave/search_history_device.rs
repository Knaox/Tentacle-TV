//! L'historique de la recherche gardé sur l'APPAREIL —
//! `octave/pages/searchHistoryDevice.ts` et `recentMusicSearches.ts` : les
//! recherches récentes (la clé d'avant, en texte seul) et les titres récemment
//! recherchés (instantanés). C'est tout l'historique face à un serveur sans
//! `music.searchHistory` ; avec elle, un MIROIR de celui du compte.

use serde_json::Value;

use super::js;
use super::search_history::{
    MUSIC_SEARCH_HISTORY_MAX, MUSIC_SEARCH_QUERY_MIN, MusicSearchHistory, MusicSearchHistoryForget,
    MusicSearchQueryEntry, MusicSearchTrackEntry, forget_in_search_history, merge_search_history,
    search_track_snapshot, squeezed,
};
use super::track::Track;
use crate::text::js_trim;

/// Ce que la clé d'avant garde de recherches sur l'appareil.
pub const DEVICE_QUERIES_MAX: usize = 8;
/// Ce que la recherche vide montre : huit recherches, six titres.
pub const RECENT_QUERIES_SHOWN: usize = 8;
pub const RECENT_TRACKS_SHOWN: usize = 6;

/// Clés de stockage : jamais renommées (l'historique de l'appareil y vit).
pub const RECENT_MUSIC_SEARCHES_KEY: &str = "tentacle_octave_recent_searches";
pub const RECENT_SEARCH_TRACKS_KEY: &str = "tentacle_octave_recent_search_tracks";
/// Posée quand l'historique de l'appareil a été versé au compte : il ne l'est qu'une fois.
pub const SEARCH_HISTORY_SYNCED_KEY: &str = "tentacle_octave_search_history_synced";

fn parsed(raw: Option<&str>) -> Value {
    raw.and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or(Value::Null)
}

/// Les recherches récentes de l'appareil (`tentacle_octave_recent_searches`, brut).
pub fn read_recent_music_searches(raw: Option<&str>) -> Vec<String> {
    parsed(raw)
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .take(DEVICE_QUERIES_MAX)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// La requête validée passe en tête (casse et espaces comparés, la forme
/// tapée gardée). Rend la liste, et s'il faut l'ÉCRIRE : une requête trop
/// courte ne change rien, et rien ne s'écrit.
pub fn push_recent_music_search(raw: Option<&str>, query: &str) -> (Vec<String>, bool) {
    let current = read_recent_music_searches(raw);
    let value = squeezed(query);
    if js::utf16_len(&value) < MUSIC_SEARCH_QUERY_MIN {
        return (current, false);
    }
    let key = value.to_lowercase();
    let next = std::iter::once(value)
        .chain(current.into_iter().filter(|known| known.to_lowercase() != key))
        .take(DEVICE_QUERIES_MAX)
        .collect();
    (next, true)
}

pub fn remove_recent_music_search(raw: Option<&str>, query: &str) -> Vec<String> {
    let key = js_trim(query).to_lowercase();
    read_recent_music_searches(raw)
        .into_iter()
        .filter(|known| known.to_lowercase() != key)
        .collect()
}

/// L'historique de l'appareil. Les recherches d'avant n'ont pas de date : elles
/// prennent celle de `now`, décroissante dans leur ordre.
pub fn read_device_search_history(
    searches_raw: Option<&str>,
    tracks_raw: Option<&str>,
    now: f64,
) -> MusicSearchHistory {
    let queries = read_recent_music_searches(searches_raw)
        .into_iter()
        .enumerate()
        .map(|(index, text)| MusicSearchQueryEntry {
            text,
            at: js::number(now - index as f64),
        })
        .collect();
    let tracks = parsed(tracks_raw)
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|entry| {
                    let at = entry.get("at").filter(|at| at.is_number())?;
                    let track = search_track_snapshot(entry.get("track"))?;
                    Some(MusicSearchTrackEntry {
                        track: Track(track.clone()),
                        at: at.clone(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    merge_search_history(
        &MusicSearchHistory::default(),
        &MusicSearchHistory { queries, tracks },
        MUSIC_SEARCH_HISTORY_MAX,
    )
}

/// Un geste sur les titres récemment recherchés de l'appareil.
pub enum TrackGesture<'a> {
    /// Un titre LANCÉ depuis des résultats : son instantané passe en tête (`rememberTrack`).
    Pick(&'a Value),
    /// La clé d'un titre à oublier (`forgetTrack`).
    Forget(&'a str),
}

/// Les titres de l'appareil après un geste, à écrire dans `tentacle_octave_recent_search_tracks` (au plus
/// `MUSIC_SEARCH_HISTORY_MAX`, le plus récent en tête, une fois par clé) ; `None` : un instantané refusé, rien à
/// écrire.
pub fn device_tracks_after(
    tracks_raw: Option<&str>,
    gesture: TrackGesture<'_>,
    now: f64,
) -> Option<Vec<MusicSearchTrackEntry>> {
    let current = read_device_search_history(None, tracks_raw, now);
    let next = match gesture {
        TrackGesture::Pick(track) => {
            let snapshot = search_track_snapshot(Some(track))?;
            let add = MusicSearchHistory {
                queries: Vec::new(),
                tracks: vec![MusicSearchTrackEntry {
                    track: Track(snapshot.clone()),
                    at: js::number(now),
                }],
            };
            merge_search_history(&current, &add, MUSIC_SEARCH_HISTORY_MAX)
        }
        TrackGesture::Forget(key) => {
            forget_in_search_history(&current, &MusicSearchHistoryForget::Track { key: key.to_owned() })
        }
    };
    Some(next.tracks)
}
