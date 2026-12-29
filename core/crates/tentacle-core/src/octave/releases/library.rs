//! Une sortie importée et la BIBLIOTHÈQUE : le serveur la dépose dans un dossier que Jellyfin voit, puis ses titres y entrent
//! un à un (`importedLibraryState`, `useImportedLibraryAlbum.ts`). Entrée en entier, sa page cède la place à celle de la
//! bibliothèque. Et ce qu'on peut verser dans une playlist (`octave.importAlbums`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::net::MusicCall;
use crate::octave::rows;

/// Où en est une sortie importée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::octave) enum Place {
    /// Tous ses titres sont dans la bibliothèque ; l'album, si un de ses titres le dit.
    Library(Option<String>),
    /// Des titres sont en route : la page se relit.
    OnTheWay,
    /// Rien de tel : elle reste lisible comme « Importé ».
    Outside,
}

/// Les titres disent où elle en est : l'album, lui, garde l'identité de l'extension. PUR.
pub(in crate::octave) fn place_of(album: &Value) -> Place {
    if album["imported"] != true {
        return Place::Outside;
    }
    if let Some(id) = album["jellyfinId"].as_str() {
        return Place::Library(Some(id.to_owned()));
    }
    let tracks = album["tracks"].as_array().map(Vec::as_slice).unwrap_or_default();
    if !tracks.is_empty() && tracks.iter().all(|track| track["jellyfinId"].is_string()) {
        let mut known = tracks.iter().filter_map(|track| track["album"]["jellyfinId"].as_str());
        return Place::Library(known.next().map(str::to_owned));
    }
    if tracks.iter().any(|track| track["availability"] == "pending") {
        return Place::OnTheWay;
    }
    Place::Outside
}

const RECENT: usize = 12;
const IMPORTS_IDLE: usize = 6;
const IMPORTS_FOUND: usize = 10;
const FOUND: u32 = 20;

/// Les albums à verser dans une playlist, prêts à dessiner.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveImportAlbums")]
pub struct ImportAlbums {
    /// Ceux de la bibliothèque : trouvés, ou les derniers arrivés tant que rien n'est cherché.
    #[ts(type = "Array<Record<string, unknown>>")]
    pub library: Vec<Value>,
    /// Les sorties importées par le compte.
    #[ts(type = "Array<Record<string, unknown>>")]
    pub imported: Vec<Value>,
}

/// « Kevin  » et « kevin » sont la même recherche.
fn plain(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Une sortie importée répond-elle à cette recherche, par son titre ou ses artistes ? PUR.
fn answers(album: &Value, wanted: &str) -> bool {
    let artists = album["artists"].as_array().into_iter().flatten();
    let names = artists.filter_map(|artist| artist["name"].as_str());
    let words: Vec<&str> = album["title"].as_str().into_iter().chain(names).collect();
    plain(&words.join(" ")).contains(wanted)
}

pub async fn import_albums(context: &CoreContext, text: &str) -> Result<ImportAlbums, Refusal> {
    let wanted = plain(text);
    // Une extension en panne ne cache pas la bibliothèque.
    let mut imported = super::shelf(context).await.unwrap_or_default();
    if wanted.is_empty() {
        let mut home = rows::music_rows(context, MusicCall::Home).await?;
        let mut library = home["recentlyAdded"].take().as_array().cloned().unwrap_or_default();
        library.truncate(RECENT);
        imported.truncate(IMPORTS_IDLE);
        return Ok(ImportAlbums { library, imported });
    }
    imported.retain(|album| answers(album, &wanted));
    imported.truncate(IMPORTS_FOUND);
    let call = MusicCall::Search {
        q: wanted,
        limit: Value::from(FOUND),
    };
    let mut found = rows::music_rows(context, call).await?;
    let library = found["albums"].take().as_array().cloned().unwrap_or_default();
    Ok(ImportAlbums { library, imported })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{Place, answers, place_of, plain};

    fn album(tracks: Value) -> Value {
        json!({ "imported": true, "jellyfinId": null, "title": "Édition  spéciale", "artists": [{ "name": "Bastien" }], "tracks": tracks })
    }

    #[test]
    fn a_release_is_in_the_library_once_all_its_tracks_are() {
        let own = json!({ "jellyfinId": "t", "album": { "jellyfinId": "al" } });
        let waits = json!({ "jellyfinId": null, "availability": "pending" });
        assert_eq!(
            place_of(&album(json!([own, own]))),
            Place::Library(Some("al".to_owned()))
        );
        assert_eq!(place_of(&album(json!([{ "jellyfinId": "t" }]))), Place::Library(None));
        assert_eq!(place_of(&album(json!([own, waits]))), Place::OnTheWay);
        assert_eq!(place_of(&album(json!([]))), Place::Outside);
        assert_eq!(
            place_of(&json!({ "tracks": [own] })),
            Place::Outside,
            "un album ordinaire"
        );
    }

    #[test]
    fn an_import_is_found_by_its_title_or_its_artist() {
        let one = album(json!([]));
        for wanted in ["édition spé", "BASTIEN", " spéciale  bastien "] {
            assert!(answers(&one, &plain(wanted)), "{wanted}");
        }
        assert!(!answers(&one, "autre"));
    }
}
