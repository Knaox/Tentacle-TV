//! LA règle « même morceau » — `music/musicLibraryMatch.ts` › `isSameTrack` : le MBID d'enregistrement tranche
//! s'il est des deux côtés ; sinon le titre de base, un artiste commun et la durée à ± 2 s ; dans un RECUEIL
//! (« Various Artists »), même titre, même album et même durée suffisent. Un titre se PRÉPARE une fois (`Twin` : ses
//! textes normalisés) et se compare ensuite autant qu'il faut — une sélection face à une playlist entière.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::text::{base_title, match_text};
use super::words::{credit_names, without_edition_groups};

const MATCH_DURATION_GAP_MS: f64 = 2_000.0;

/// L'identifiant MusicBrainz de « Various Artists » (artiste spécial des compilations).
const VARIOUS_ARTISTS_MBID: &str = "89ad4ac3-39f7-470e-963a-56509c546377";
const VARIOUS_NAMES: [&str; 14] = [
    "various artists",
    "various artist",
    "various",
    "va",
    "v a",
    "artistes divers",
    "artistes varies",
    "divers",
    "varios artistas",
    "diversos artistas",
    "artisti vari",
    "verschiedene interpreten",
    "verschiedene kunstler",
    "multiple artists",
];

/// Un artiste crédité (`MatchArtist`, et l'artiste d'un `MusicTrack`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export, export_to = "octave/", rename = "OctaveMatchArtist")]
pub struct MatchArtist {
    pub name: String,
    pub mbid: Option<String>,
}

/// Ce qu'il faut d'un titre pour le comparer (`MatchableTrack`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/", rename = "OctaveMatchableTrack")]
pub struct MatchableTrack {
    pub title: String,
    pub artists: Vec<MatchArtist>,
    pub album_title: Option<String>,
    pub duration_ms: Option<f64>,
    pub recording: Option<String>,
    /// L'artiste de l'ALBUM : « Various Artists » y dit un recueil.
    pub album_artist: Option<String>,
}

fn is_various(artist: &MatchArtist) -> bool {
    artist.mbid.as_deref() == Some(VARIOUS_ARTISTS_MBID) || VARIOUS_NAMES.contains(&match_text(&artist.name).as_str())
}

/// Un titre PRÉPARÉ : ses textes normalisés, une fois pour toutes ses comparaisons.
pub struct Twin {
    title: String,
    base: String,
    /// Le titre de l'album : normalisé, de base, sans édition.
    album: Option<[String; 3]>,
    duration: Option<f64>,
    recording: Option<String>,
    compilation: bool,
    /// Les MBID d'artiste qui comptent (jamais celui de « Various Artists »).
    mbids: Vec<String>,
    /// Les noms des crédits, découpés (jamais « Various Artists »).
    names: HashSet<String>,
}

impl Twin {
    pub fn of(track: &MatchableTrack) -> Self {
        let real: Vec<&MatchArtist> = track.artists.iter().filter(|artist| !is_various(artist)).collect();
        let various_credit = real.is_empty();
        let various_album = track
            .album_artist
            .as_deref()
            .is_some_and(|name| VARIOUS_NAMES.contains(&match_text(name).as_str()));
        Self {
            title: match_text(&track.title),
            base: base_title(&track.title),
            album: track.album_title.as_deref().map(|album| {
                [
                    match_text(album),
                    base_title(album),
                    match_text(&without_edition_groups(album)),
                ]
            }),
            duration: track.duration_ms,
            recording: track.recording.clone(),
            compilation: various_credit || various_album,
            mbids: track
                .artists
                .iter()
                .filter_map(|artist| artist.mbid.clone())
                .filter(|mbid| mbid != VARIOUS_ARTISTS_MBID)
                .collect(),
            names: credit_names(real.iter().map(|artist| artist.name.as_str())),
        }
    }
}

/// `true` si les deux durées sont connues et à ± 2 s ; `None` si l'une manque.
fn close_duration(a: Option<f64>, b: Option<f64>) -> Option<bool> {
    match (a, b) {
        (Some(a), Some(b)) if a > 0.0 && b > 0.0 => Some((a - b).abs() <= MATCH_DURATION_GAP_MS),
        _ => None,
    }
}

/// Le verdict des MBID : ils tranchent s'ils sont là tous les deux.
fn mbid_verdict(a: Option<&str>, b: Option<&str>) -> Option<bool> {
    match (a, b) {
        (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => Some(a.to_lowercase() == b.to_lowercase()),
        _ => None,
    }
}

fn share_artist(a: &Twin, b: &Twin) -> bool {
    b.mbids.iter().any(|mbid| a.mbids.contains(mbid)) || b.names.iter().any(|name| a.names.contains(name))
}

/// Un titre (`candidate`) EST-il ce titre (`own`) ? — `isSameTrack`.
pub fn same_twin(own: &Twin, candidate: &Twin) -> bool {
    let titled = own.title == candidate.title || own.base == candidate.base;
    let same_album = match (&own.album, &candidate.album) {
        (Some(a), Some(b)) => a[0] == b[0] || a[1] == b[1] || a[2] == b[2],
        _ => false,
    };
    let close = close_duration(own.duration, candidate.duration);
    if titled && same_album && (own.compilation || candidate.compilation) && close == Some(true) {
        return true;
    }
    if let Some(verdict) = mbid_verdict(own.recording.as_deref(), candidate.recording.as_deref()) {
        return verdict;
    }
    titled && close != Some(false) && share_artist(own, candidate)
}

/// `isSameTrack`, pour deux titres pris une seule fois.
pub fn is_same_track(own: &MatchableTrack, candidate: &MatchableTrack) -> bool {
    same_twin(&Twin::of(own), &Twin::of(candidate))
}

/// Ce qu'il faut d'un album pour le comparer (`MatchableAlbum`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MatchableAlbum {
    pub title: String,
    pub artists: Vec<MatchArtist>,
    pub release: Option<String>,
    pub release_group: Option<String>,
    /// Un recueil (compilation, bande originale) : « Various Artists » y est un artiste comme un autre.
    pub compilation: bool,
}

/// Un album de l'extension (`candidate`) EST-il cet album de la bibliothèque (`own`) ? — `isSameAlbum` : la
/// parution, puis le groupe de parutions tranchent ; sinon le même titre et un artiste commun ; un recueil, le
/// titre exact.
pub fn is_same_album(own: &MatchableAlbum, candidate: &MatchableAlbum) -> bool {
    let by_release = mbid_verdict(own.release.as_deref(), candidate.release.as_deref());
    if by_release == Some(true) {
        return true;
    }
    if let Some(verdict) = mbid_verdict(own.release_group.as_deref(), candidate.release_group.as_deref()) {
        return verdict;
    }
    if by_release == Some(false) {
        return false;
    }
    let exact = match_text(&own.title) == match_text(&candidate.title);
    if !exact && base_title(&own.title) != base_title(&candidate.title) {
        return false;
    }
    // Les crédits d'un album se comparent comme ceux d'un titre (MBID, puis noms découpés ; jamais « Various »).
    let credits = |album: &MatchableAlbum| {
        Twin::of(&MatchableTrack {
            artists: album.artists.clone(),
            ..MatchableTrack::default()
        })
    };
    if share_artist(&credits(own), &credits(candidate)) {
        return true;
    }
    let various_credit = |artists: &[MatchArtist]| artists.iter().all(is_various);
    let recueil =
        own.compilation || candidate.compilation || various_credit(&own.artists) || various_credit(&candidate.artists);
    recueil && exact
}
