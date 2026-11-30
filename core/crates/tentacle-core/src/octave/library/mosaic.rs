//! La JAQUETTE d'une playlist composée par Tentacle — portage de `music/musicMosaic.ts` (shared), la règle
//! que le serveur applique aux titres de la bibliothèque (`MusicPlaylist.mosaic`). Hors ligne, le moteur
//! l'applique aux titres GARDÉS avec leurs pochettes locales : mêmes titres, même jour, mêmes albums — la
//! jaquette d'Octave hors ligne est celle d'en ligne (vague 4J, J-7).
//!
//! - une case par ALBUM, jamais deux fois la même image (une pochette d'artiste n'est pas d'album) ;
//! - quatre albums ou plus : quatre cases ; moins : UNE pochette ;
//! - le choix tourne avec la PÉRIODE (un jour UTC), la note tirée de (playlist, période, album) ;
//! - une case revient à un album de la fin de la playlist (les ajouts récents) ; les autres varient
//!   les artistes tant qu'il y en a assez.

use std::collections::{HashMap, HashSet};

use unicode_normalization::UnicodeNormalization;

use crate::octave::track::Track;

const CELLS: usize = 4;
/// La rotation : un jour (UTC), le même pour le serveur et l'appareil.
const PERIOD_MS: i64 = 86_400_000;
const RECENT_MIN: usize = 4;
const RECENT_SHARE: f64 = 0.2;
const ARTWORK_PATH: &str = "/api/music/artwork/";

/// Un album candidat : son identité, son artiste, l'image à montrer, sa place la plus basse.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub album: String,
    pub artist: Option<String>,
    pub url: String,
    pub last: usize,
}

fn plain(value: &str) -> String {
    value.nfkc().collect::<String>().trim().to_lowercase()
}

fn plain_id(id: &str) -> String {
    id.replace('-', "").to_lowercase()
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = (bytes[at] == b'%')
            .then(|| text.get(at + 1..at + 3))
            .flatten()
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match hex {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Le propriétaire d'une pochette du serveur (`/api/music/artwork/<id>`), en minuscules ; `None` ailleurs.
pub fn artwork_owner(url: &str) -> Option<String> {
    let rest = &url[url.find(ARTWORK_PATH)? + ARTWORK_PATH.len()..];
    let id: &str = rest.split(['/', '?', '#']).next().filter(|id| !id.is_empty())?;
    Some(percent_decode(id).replace('-', "").to_lowercase())
}

fn text<'a>(value: Option<&'a serde_json::Value>, key: &str) -> Option<&'a str> {
    value?.get(key)?.as_str().filter(|text| !text.is_empty())
}

/// L'identité de l'album d'un titre : son élément Jellyfin, sinon son nom et son premier artiste.
pub fn album_key(track: &Track) -> Option<String> {
    let album = track.field("album");
    if let Some(id) = text(album, "jellyfinId") {
        return Some(format!("jf:{}", plain_id(id)));
    }
    let title = text(album, "title").map(plain).unwrap_or_default();
    let first = track.field("artists").and_then(|artists| artists.get(0));
    (!title.is_empty()).then(|| format!("t:{title}|{}", plain(text(first, "name").unwrap_or(""))))
}

fn is_artist_image(track: &Track, url: &str) -> bool {
    let Some(owner) = artwork_owner(url) else { return false };
    track
        .field("artists")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .any(|artist| text(Some(artist), "jellyfinId").is_some_and(|id| plain_id(id) == owner))
}

/// Les albums candidats, dans l'ordre de leur premier titre ; `display` donne l'image À MONTRER (la
/// pochette locale d'un titre gardé). L'éligibilité se juge toujours sur `artworkUrl` (l'image du serveur).
pub fn candidates(tracks: &[Track], display: impl Fn(&Track) -> Option<String>) -> Vec<Candidate> {
    let mut by_album: Vec<Candidate> = Vec::new();
    let mut last_of: HashMap<String, usize> = HashMap::new();
    let mut urls: HashSet<String> = HashSet::new();
    for (index, track) in tracks.iter().enumerate() {
        let Some(album) = album_key(track) else { continue };
        last_of.insert(album.clone(), index);
        let Some(server) = track.text("artworkUrl").filter(|url| !url.is_empty()) else {
            continue;
        };
        if by_album.iter().any(|known| known.album == album) || is_artist_image(track, server) {
            continue;
        }
        let Some(url) = display(track).filter(|url| !url.is_empty() && !urls.contains(url)) else {
            continue;
        };
        urls.insert(url.clone());
        let first = track.field("artists").and_then(|artists| artists.get(0));
        let artist = first.map(|artist| match text(Some(artist), "jellyfinId") {
            Some(id) => format!("jf:{}", plain_id(id)),
            None => plain(text(Some(artist), "name").unwrap_or("")),
        });
        by_album.push(Candidate {
            album,
            artist,
            url,
            last: index,
        });
    }
    for candidate in &mut by_album {
        candidate.last = last_of.get(&candidate.album).copied().unwrap_or(candidate.last);
    }
    by_album
}

/// FNV-1a 32 bits sur les unités UTF-16, puis le brassage final de murmur3 (`score`).
fn score(text: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for unit in text.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 13;
    hash = hash.wrapping_mul(0xc2b2_ae35);
    hash ^= hash >> 16;
    hash
}

/// Les images de la jaquette (1 ou 4 ; aucune sans candidat), pour `subject` (la playlist) à `now_ms`.
pub fn pick(candidates: &[Candidate], subject: &str, now_ms: i64) -> Vec<String> {
    if candidates.is_empty() {
        return Vec::new();
    }
    let seed = format!("{subject}|{}|", now_ms.div_euclid(PERIOD_MS));
    let mut ranked: Vec<(&Candidate, u32)> = candidates
        .iter()
        .map(|candidate| (candidate, score(&format!("{seed}{}", candidate.album))))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.album.cmp(&b.0.album)));
    let ranked: Vec<&Candidate> = ranked.into_iter().map(|(candidate, _)| candidate).collect();
    if candidates.len() < CELLS {
        return vec![ranked[0].url.clone()];
    }
    let recent_count = RECENT_MIN.max((candidates.len() as f64 * RECENT_SHARE).ceil() as usize);
    let mut by_last: Vec<&Candidate> = candidates.iter().collect();
    by_last.sort_by_key(|candidate| std::cmp::Reverse(candidate.last));
    let recent: HashSet<&str> = by_last
        .iter()
        .take(recent_count)
        .map(|candidate| candidate.album.as_str())
        .collect();
    let Some(fresh) = ranked
        .iter()
        .find(|candidate| recent.contains(candidate.album.as_str()))
    else {
        return vec![ranked[0].url.clone()];
    };
    let mut chosen: Vec<&Candidate> = vec![fresh];
    let mut artists: HashSet<Option<&str>> = HashSet::from([fresh.artist.as_deref()]);
    for candidate in &ranked {
        if chosen.len() == CELLS {
            break;
        }
        if chosen.iter().any(|known| std::ptr::eq(*known, *candidate)) || artists.contains(&candidate.artist.as_deref())
        {
            continue;
        }
        chosen.push(candidate);
        artists.insert(candidate.artist.as_deref());
    }
    for candidate in &ranked {
        if chosen.len() == CELLS {
            break;
        }
        if !chosen.iter().any(|known| std::ptr::eq(*known, *candidate)) {
            chosen.push(candidate);
        }
    }
    chosen.into_iter().map(|candidate| candidate.url.clone()).collect()
}

#[cfg(test)]
#[path = "mosaic_tests.rs"]
mod tests;
