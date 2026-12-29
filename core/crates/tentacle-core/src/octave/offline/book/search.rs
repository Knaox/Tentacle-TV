//! CHERCHER SANS RÉSEAU, dans la musique gardée (`music/keptSearch.ts`) : la pertinence des autres recherches (`search_score`,
//! accents et casse ignorés, mots soudés ou dispersés), sur le titre, l'artiste et l'album de chaque titre, et sur le nom des
//! albums et playlists gardés en entier. Un titre qui répond passe devant un artiste qui répond.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::device::{KeptCard, found, searched};
use crate::context::CoreContext;
use crate::library::search::text::search_score;
use crate::octave::track::Track;

const MAX_TRACKS: usize = 50;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct KeptFound {
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<Value>,
    pub collections: Vec<KeptCard>,
}

/// Le meilleur de ce qui répond : le titre, puis l'artiste, puis l'album.
#[allow(clippy::cast_precision_loss)]
fn weighed(query: &str, words: [(&str, f64); 3]) -> f64 {
    let score = |(text, weight): (&str, f64)| search_score(text, query) as f64 * weight;
    words.into_iter().map(score).fold(0.0, f64::max)
}

fn track_score(track: &Track, query: &str) -> f64 {
    let artists: Vec<&str> = track
        .field("artists")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|artist| artist["name"].as_str())
        .collect();
    let album = track.field("album").and_then(|album| album["title"].as_str());
    weighed(
        query,
        [
            (track.text("title").unwrap_or_default(), 1.0),
            (&artists.join(" "), 0.9),
            (album.unwrap_or_default(), 0.8),
        ],
    )
}

/// Ce qui répond, le meilleur d'abord ; à égalité, l'ordre reçu. PUR.
fn ranked<T>(items: Vec<T>, score: impl Fn(&T) -> f64) -> Vec<T> {
    let mut scored: Vec<(f64, T)> = items.into_iter().map(|item| (score(&item), item)).collect();
    scored.retain(|(score, _)| *score > 0.0);
    scored.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    scored.into_iter().map(|(_, item)| item).collect()
}

pub fn search(context: &CoreContext, query: &str) -> KeptFound {
    if query.trim().is_empty() {
        return KeptFound::default();
    }
    let model = searched(context);
    let mut tracks = ranked(model.tracks, |track| track_score(track, query));
    tracks.truncate(MAX_TRACKS);
    let collections = ranked(model.collections, |one| {
        let subtitle = one.subtitle.as_deref().unwrap_or_default();
        weighed(query, [(&one.title, 1.0), (subtitle, 0.9), ("", 0.0)])
    });
    let (tracks, collections) = found(context, tracks, &collections);
    KeptFound { tracks, collections }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn track(title: &str, artist: &str, album: &str) -> Track {
        let Value::Object(fields) =
            json!({ "key": title, "title": title, "artists": [{ "name": artist }], "album": { "title": album } })
        else {
            unreachable!()
        };
        Track(fields)
    }

    #[test]
    fn a_title_goes_before_an_artist_and_an_artist_before_an_album() {
        let all = vec![
            track("Autre", "X", "Lune"),
            track("Autre encore", "Lune", "Y"),
            track("Lune", "Z", "Y"),
            track("Rien", "Z", "Y"),
        ];
        let titles: Vec<String> = ranked(all, |one| track_score(one, "lùne"))
            .iter()
            .map(|one| one.text("title").unwrap_or_default().to_owned())
            .collect();
        assert_eq!(titles, ["Lune", "Autre encore", "Autre"]);
    }
}
