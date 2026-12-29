//! LE « DÉJÀ ÉCOUTÉ », relié aux recherches récentes (`searchHomeModel.ts`) : pour chaque recherche, la plus récente d'abord, ce
//! qu'on a écouté ENSUITE, puis l'historique de la bibliothèque, qui connaît aussi les autres appareils. PUR.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::octave::lists::list_view::search_tokens;
use crate::octave::pages::suggestions::matches_draft;

const CARDS_MAX: usize = 4;
const TRACKS_PER_CARD: usize = 2;

/// L'album écouté après une recherche.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveListenedAlbum")]
pub struct ListenedAlbum {
    pub title: String,
    pub artists: String,
    pub artwork_url: Option<String>,
    /// Sa pochette, prête.
    #[serde(default)]
    #[ts(type = "Record<string, unknown> | null")]
    pub artwork: Value,
    /// Où l'ouvrir ; `null` : nulle part.
    pub target: Option<String>,
}

/// Ce qu'on a écouté après une recherche : l'album s'il se sait, et deux titres au plus.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveListenedCard")]
pub struct ListenedCard {
    /// Stable : la recherche, pliée.
    pub id: String,
    pub query: String,
    pub album: Option<ListenedAlbum>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub tracks: Vec<Value>,
}

fn fold(text: &str) -> String {
    search_tokens(text).join(" ")
}

fn artists_of(track: &Value) -> String {
    let artists = track["artists"].as_array().into_iter().flatten();
    artists
        .filter_map(|artist| artist["name"].as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn text_of(track: &Value) -> String {
    let title = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    format!(
        "{} {} {}",
        title(&track["title"]),
        artists_of(track),
        title(&track["album"]["title"])
    )
}

/// Un titre écouté, et où ouvrir son album.
struct Candidate<'a> {
    track: &'a Value,
    target: Option<&'a str>,
}

impl<'a> Candidate<'a> {
    fn of_listen(listen: &'a Value) -> Self {
        let track = &listen["track"];
        Self {
            track,
            target: listen["albumTarget"]
                .as_str()
                .or_else(|| track["album"]["jellyfinId"].as_str()),
        }
    }

    fn of_track(track: &'a Value) -> Self {
        Self {
            track,
            target: track["album"]["jellyfinId"].as_str(),
        }
    }

    /// Deux titres d'un même album : même cible, sinon même nom d'album et même artiste.
    fn album_key(&self) -> String {
        if let Some(target) = self.target {
            return format!("t:{target}");
        }
        match self.track["album"]["title"].as_str().filter(|title| !title.is_empty()) {
            Some(title) => {
                let artist = self.track["artists"][0]["name"].as_str().unwrap_or_default();
                format!("a:{}|{}", fold(title), fold(artist))
            }
            None => format!("k:{}", self.track["key"].as_str().unwrap_or_default()),
        }
    }

    fn has_album(&self) -> bool {
        self.track["album"]["title"]
            .as_str()
            .is_some_and(|title| !title.is_empty())
    }
}

/// Ce qu'on a écouté après cette recherche : la file qui en est née, ou un titre dont le texte lui répond ; puis l'historique
/// de la bibliothèque.
fn candidates<'a>(query: &str, listens: &'a [Value], history: &'a [Value]) -> Vec<Candidate<'a>> {
    let words = search_tokens(query);
    let folded = words.join(" ");
    let mut seen: HashSet<&str> = HashSet::new();
    let mut out = Vec::new();
    for listen in listens {
        let track = &listen["track"];
        let linked = listen["query"].as_str().is_some_and(|query| fold(query) == folded);
        if (linked || matches_draft(&words, &text_of(track))) && seen.insert(track["key"].as_str().unwrap_or_default())
        {
            out.push(Candidate::of_listen(listen));
        }
    }
    for track in history {
        if matches_draft(&words, &text_of(track)) && seen.insert(track["key"].as_str().unwrap_or_default()) {
            out.push(Candidate::of_track(track));
        }
    }
    out
}

/// L'album dont une écoute est née d'une recherche lui APPARTIENT : une autre recherche ne le montre pas à sa place.
fn owners(recents: &[String], listens: &[Value]) -> HashMap<String, String> {
    let known: HashSet<String> = recents.iter().map(|query| fold(query)).collect();
    let mut out = HashMap::new();
    for listen in listens {
        let Some(owner) = listen["query"].as_str().map(fold).filter(|owner| known.contains(owner)) else {
            continue;
        };
        out.entry(Candidate::of_listen(listen).album_key()).or_insert(owner);
    }
    out
}

/// Une carte par recherche, quatre au plus ; un album, un titre, dit une seule fois (`buildListenedCards`). PUR.
pub(super) fn listened_cards(recents: &[String], listens: &[Value], history: &[Value]) -> Vec<ListenedCard> {
    let owners = owners(recents, listens);
    let (mut albums, mut tracks): (HashSet<String>, HashSet<String>) = Default::default();
    let mut cards = Vec::new();
    for query in recents {
        let folded = fold(query);
        if cards.len() >= CARDS_MAX {
            break;
        }
        if folded.is_empty() {
            continue;
        }
        let found = candidates(query, listens, history);
        let mine = |key: &str| owners.get(key).is_none_or(|owner| *owner == folded);
        let album = found.iter().find(|one| {
            let key = one.album_key();
            one.has_album() && !albums.contains(&key) && mine(&key)
        });
        let key_of = |one: &Candidate| one.track["key"].as_str().unwrap_or_default().to_owned();
        let mut shown: Vec<Value> = found
            .iter()
            .filter(|one| !tracks.contains(&key_of(one)) && mine(&one.album_key()))
            .take(TRACKS_PER_CARD)
            .map(|one| one.track.clone())
            .collect();
        if album.is_none() && shown.is_empty() {
            continue;
        }
        tracks.extend(
            shown
                .iter()
                .filter_map(|track| track["key"].as_str())
                .map(str::to_owned),
        );
        if let Some(one) = album {
            albums.insert(one.album_key());
            if shown.is_empty() {
                shown.push(one.track.clone());
            }
        }
        cards.push(ListenedCard {
            id: folded,
            query: query.clone(),
            album: album.map(|one| ListenedAlbum {
                title: one.track["album"]["title"].as_str().unwrap_or_default().to_owned(),
                artists: artists_of(one.track),
                artwork_url: one.track["artworkUrl"].as_str().map(str::to_owned),
                artwork: Value::Null,
                target: one.target.map(str::to_owned),
            }),
            tracks: shown,
        });
    }
    cards
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn track(key: &str, title: &str, artist: &str, album: Option<&str>) -> Value {
        json!({ "key": key, "title": title, "artists": [{ "name": artist }], "artworkUrl": null,
            "album": album.map(|title| json!({ "title": title, "jellyfinId": null })) })
    }

    fn listen(track: Value, query: Option<&str>, target: Option<&str>) -> Value {
        json!({ "track": track, "query": query, "albumTarget": target, "at": 1 })
    }

    #[test]
    fn each_search_gets_its_own_card_and_nothing_is_said_twice() {
        let recents = ["imagine dragons".to_owned(), "imagine".to_owned(), "vide".to_owned()];
        let listens = [
            listen(
                track("a", "Believer", "Imagine Dragons", Some("Evolve")),
                None,
                Some("al1"),
            ),
            listen(
                track("b", "Imagine", "John Lennon", Some("Imagine")),
                Some("imagine"),
                Some("al2"),
            ),
        ];
        let history = [track("c", "Thunder", "Imagine Dragons", Some("Evolve"))];
        let cards = listened_cards(&recents, &listens, &history);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].album.as_ref().unwrap().target.as_deref(), Some("al1"));
        let keys = |card: &ListenedCard| -> Vec<String> {
            card.tracks
                .iter()
                .map(|track| track["key"].as_str().unwrap().to_owned())
                .collect()
        };
        assert_eq!(keys(&cards[0]), ["a", "c"]);
        assert_eq!(cards[1].album.as_ref().unwrap().title, "Imagine");
        assert_eq!(keys(&cards[1]), ["b"], "un titre d'Imagine Dragons est déjà dit");
    }
}
