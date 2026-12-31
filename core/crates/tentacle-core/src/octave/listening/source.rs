//! D'OÙ joue la musique (« Lu depuis la playlist… ») et la page où l'on y retourne — portage de `nowPlayingSource.ts`
//! (mobile). Lu sur le contexte de la file, posé par la page qui a lancé la lecture. PUR.
//!
//! Un album, une playlist, un artiste, « Titres likés », une ambiance : la page même. Tout le reste (accueil, recherche,
//! mix du jour, titres de l'appareil) n'a pas de page à rouvrir : l'ALBUM du titre, s'il en a un où aller.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::octave::mode::paths::{entity_target, octave_path};
use crate::octave::track::Track;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePlayingFrom")]
pub struct PlayingFrom {
    /// « album », « playlist », « externalPlaylist », « artist », « liked », « mood ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    /// La clé i18n (espace `music`) de la ligne du dessus.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kicker_key: crate::wire::FixedStr,
    /// L'identifiant de la page (`null` : « Titres likés »).
    pub id: Option<String>,
    /// L'adresse de la page, dans Octave.
    pub path: String,
    /// Son nom, si le titre en cours le dit ; celui d'une playlist vient de la liste du compte (`names.rs`).
    pub name: Option<String>,
}

fn from(kind: &'static str, kicker_key: &'static str, id: Option<&str>, name: Option<String>) -> Option<PlayingFrom> {
    Some(PlayingFrom {
        kind,
        kicker_key,
        id: id.map(str::to_owned),
        path: octave_path(kind, id)?,
        name: name.filter(|name| !name.is_empty()),
    })
}

/// Où mène un album ou un artiste du titre.
fn target_of(entity: &Value) -> Option<String> {
    let external = entity["external"]["pluginId"]
        .as_str()
        .zip(entity["external"]["id"].as_str());
    entity_target(entity["jellyfinId"].as_str(), external)
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

fn album_of(track: &Track) -> Option<PlayingFrom> {
    let album = track.field("album")?;
    let target = target_of(album)?;
    from(
        "album",
        "nowPlayingSource.fromAlbum",
        Some(&target),
        text(&album["title"]),
    )
}

/// Les pages du titre lui-même : son album, et le premier de ses artistes qui en a une.
pub fn pages_of(track: &Track) -> (Option<String>, Option<String>) {
    let artists = track.field("artists").and_then(Value::as_array);
    let artist = artists.into_iter().flatten().find_map(target_of);
    let album = track.field("album").and_then(target_of);
    (
        album.and_then(|id| octave_path("album", Some(&id))),
        artist.and_then(|id| octave_path("artist", Some(&id))),
    )
}

pub fn playing_from(context_id: Option<&str>, track: &Track) -> Option<PlayingFrom> {
    let context_id = context_id.unwrap_or("");
    if matches!(context_id, "liked" | "playlist:liked") {
        return from("liked", "nowPlayingSource.fromLiked", None, None);
    }
    match context_id.split_once(':').filter(|(_, id)| !id.is_empty()) {
        Some(("album", id)) => {
            // Le nom : celui de l'album du titre, s'il s'agit bien de lui.
            let own = track
                .field("album")
                .filter(|album| target_of(album).as_deref() == Some(id));
            from(
                "album",
                "nowPlayingSource.fromAlbum",
                Some(id),
                own.and_then(|album| text(&album["title"])),
            )
        }
        // Une playlist d'extension : son contexte ENTIER est la clé de sa page.
        Some(("playlist", id)) if id.starts_with("ext:") => from(
            "externalPlaylist",
            "nowPlayingSource.fromPlaylist",
            Some(context_id),
            None,
        ),
        Some(("playlist", id)) => from("playlist", "nowPlayingSource.fromPlaylist", Some(id), None),
        Some(("artist", id)) => {
            let artists = track.field("artists").and_then(Value::as_array);
            let known = artists
                .into_iter()
                .flatten()
                .find(|artist| target_of(artist).as_deref() == Some(id));
            from(
                "artist",
                "nowPlayingSource.fromArtist",
                Some(id),
                known.and_then(|artist| text(&artist["name"])),
            )
        }
        Some(("mood", id)) => from("mood", "nowPlayingSource.fromMood", Some(id), None),
        _ => album_of(track),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{pages_of, playing_from};
    use crate::octave::track::fixtures;

    /// Les cas de `nowPlayingSource.test.ts` : le contexte, l'adresse, le nom.
    #[test]
    fn each_context_leads_back_to_its_page() {
        let track = fixtures::from(json!({ "key": "jf:1", "title": "Ressac",
            "album": { "jellyfinId": "a1", "title": "Nuit" },
            "artists": [{ "jellyfinId": "b1", "name": "Air" }, { "external": { "pluginId": "demo", "id": "x" }, "name": "Nacre" }] }));
        let cases = [
            ("album:a1", "/octave/album/a1", Some("Nuit")),
            ("album:autre", "/octave/album/autre", None),
            ("playlist:p1", "/octave/playlist/p1", None),
            ("playlist:ext:demo:p2", "/octave/mix/playlist%3Aext%3Ademo%3Ap2", None),
            ("artist:b1", "/octave/artist/b1", Some("Air")),
            ("artist:ext:demo:x", "/octave/artist/ext%3Ademo%3Ax", Some("Nacre")),
            ("liked", "/octave/liked", None),
            ("playlist:liked", "/octave/liked", None),
            ("mood:calme", "/octave/mood/calme", None),
            ("search:air", "/octave/album/a1", Some("Nuit")),
            ("album:", "/octave/album/a1", Some("Nuit")),
            ("", "/octave/album/a1", Some("Nuit")),
        ];
        for (context, path, name) in cases {
            let from = playing_from(Some(context), &track).expect(context);
            assert_eq!((from.path.as_str(), from.name.as_deref()), (path, name), "{context}");
        }
        assert_eq!(
            pages_of(&track),
            (
                Some("/octave/album/a1".to_owned()),
                Some("/octave/artist/b1".to_owned())
            )
        );
        let alone = fixtures::from(json!({ "key": "ext:demo:1", "title": "Seul", "artists": [] }));
        assert_eq!(playing_from(Some("home"), &alone), None, "nulle part où aller");
        assert_eq!(pages_of(&alone), (None, None));
    }
}
