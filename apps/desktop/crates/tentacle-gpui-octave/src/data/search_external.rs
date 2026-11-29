//! La recherche HORS BIBLIOTHÈQUE d'Octave — `useOctaveSearch` (api-client), `pluginMusic/useMusicSearch.ts` : à
//! côté de la bibliothèque, la recherche de l'EXTENSION DE MUSIQUE de la séance, progressive (une page, puis celles
//! de son curseur tant qu'elle n'a pas fini, seize au plus), fusionnée par le moteur (la bibliothèque gagne), puis
//! MISE EN PAGE avec la bibliothèque par le moteur (`octave.page` › `searchLayout`).
//!
//! L'écran ne connaît pas l'extension : le moteur lit ce qu'elle déclare (son contrat `music`). Sans extension (ou
//! en direct), la première demande répond « rien » et la page reste celle de la bibliothèque, sans erreur.

use serde_json::{Value, json};
use tentacle_client::Client;

use super::door;
use super::models::{Album, Artist, Playlist, Track};

/// `MAX_PAGES` : seize pages couvrent une recherche entière de l'extension.
pub const MAX_PAGES: usize = 16;
/// `REVEAL_CAP_MS` : au-delà, la bibliothèque se montre seule, la section de l'extension garde sa place.
pub const REVEAL_CAP_MS: u64 = 1_500;

async fn extension(client: &Client, mut call: Value) -> Result<Value, String> {
    call["type"] = json!("extension");
    door::ask(client, call).await
}

/// Une extension sert-elle la musique hors bibliothèque ? Sans elle (ou en direct) : rien ne partira.
pub async fn serves(client: &Client) -> bool {
    extension(client, json!({ "call": "provider" }))
        .await
        .is_ok_and(|provider| !provider.is_null())
}

/// UNE page de la recherche de l'extension (`null` : rien à demander).
pub async fn page(client: &Client, query: &str, cursor: Option<&str>) -> Result<Value, String> {
    extension(
        client,
        json!({ "call": "search", "q": query, "limit": 20, "cursor": cursor }),
    )
    .await
}

/// La page suivante à demander : son curseur, tant que l'extension n'a pas fini (`getNextPageParam`).
pub fn next_cursor(pages: &[Value]) -> Option<String> {
    let last = pages.last()?;
    let open = last["complete"] != true && pages.len() < MAX_PAGES;
    open.then(|| {
        last["cursor"]
            .as_str()
            .filter(|cursor| !cursor.is_empty())
            .map(str::to_owned)
    })
    .flatten()
}

/// Les MBID (d'enregistrement, de parution) que la bibliothèque a pour cette recherche : la bibliothèque gagne.
fn library_mbids(library: &Value, list: &str, field: &str) -> Vec<String> {
    library[list]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["mbids"][field].as_str())
        .map(|mbid| mbid.trim().to_lowercase())
        .filter(|mbid| !mbid.is_empty())
        .collect()
}

/// Les pages mises bout à bout par le moteur (`mergeExternalMusicPages`).
pub async fn merge(client: &Client, pages: &[Value], library: &Value) -> Result<Value, String> {
    extension(
        client,
        json!({ "call": "searchMerge", "pages": pages,
            "libraryRecordings": library_mbids(library, "tracks", "recording"),
            "libraryReleases": library_mbids(library, "albums", "release") }),
    )
    .await
}

/// Une playlist de l'extension (`ExternalMusicPlaylist`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExternalPlaylist {
    pub key: String,
    pub title: String,
    pub owner: Option<String>,
    pub track_count: Option<f64>,
    pub artwork_url: Option<String>,
    pub raw: Value,
}

impl ExternalPlaylist {
    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            key: value["key"].as_str()?.to_owned(),
            title: value["title"].as_str().unwrap_or_default().to_owned(),
            owner: value["owner"].as_str().map(str::to_owned),
            track_count: value["trackCount"].as_f64(),
            artwork_url: value["artworkUrl"].as_str().map(str::to_owned),
            raw: value.clone(),
        })
    }
}

/// Le meilleur résultat montré (`TopResult`).
#[derive(Clone, Debug, PartialEq)]
pub enum Top {
    Track(Track),
    Album(Album),
    Artist(Artist),
    Playlist(ExternalPlaylist),
}

/// La page d'une recherche (`SearchLayout`), telle que le moteur l'a mise en page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub top: Option<Top>,
    pub side_tracks: Vec<Track>,
    pub tracks: Vec<Track>,
    pub albums: Vec<Album>,
    pub artists: Vec<Artist>,
    pub library_playlists: Vec<Playlist>,
    pub external_playlists: Vec<ExternalPlaylist>,
    pub empty: bool,
}

impl Layout {
    pub fn read(value: &Value) -> Self {
        let top = &value["top"];
        let top = match top["kind"].as_str() {
            Some("track") => Track::from_value(&top["track"]).map(Top::Track),
            Some("album") => Album::from_value(&top["album"]).map(Top::Album),
            Some("artist") => Artist::from_value(&top["artist"]).map(Top::Artist),
            Some("playlist") => ExternalPlaylist::read(&top["playlist"]).map(Top::Playlist),
            _ => None,
        };
        Self {
            top,
            side_tracks: Track::list(value.get("sideTracks")),
            tracks: Track::list(value.get("tracks")),
            albums: Album::list(value.get("albums")),
            artists: Artist::list(value.get("artists")),
            library_playlists: Playlist::list(value.get("libraryPlaylists")),
            external_playlists: value["externalPlaylists"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(ExternalPlaylist::read)
                .collect(),
            empty: value["empty"] == true,
        }
    }
}

/// La mise en page par le moteur : la réponse de la bibliothèque et les listes MONTRÉES de l'extension (`null` :
/// aucune, ou pas encore).
pub async fn layout(client: &Client, library: &Value, external: &Value) -> Result<Layout, String> {
    let told = door::ask(
        client,
        json!({ "type": "page", "op": "searchLayout", "library": library, "external": external }),
    )
    .await?;
    Ok(Layout::read(&told["searchLayout"]))
}

/// `RESULTS_PREFETCHED` : les titres de l'extension annoncés d'une recherche.
const RESULTS_PREFETCHED: usize = 3;

/// Les titres à annoncer à l'extension pour qu'elle prépare leur lecture (`resultsToAnnounce`, recherche VALIDÉE :
/// une page non provisoire, les trois premiers, une fois par recherche) ; rien sinon.
pub fn to_announce(merged: &Value) -> Vec<String> {
    if merged["provisional"] == true {
        return Vec::new();
    }
    merged["tracks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|track| track.pointer("/external/id").and_then(Value::as_str))
        .take(RESULTS_PREFETCHED)
        .map(str::to_owned)
        .collect()
}

/// L'annonce (silencieuse : l'extension prépare, rien ne revient).
pub async fn announce(client: &Client, ids: Vec<String>) {
    let _ = extension(client, json!({ "call": "prefetch", "ids": ids, "intent": "results" })).await;
}

/// L'extension a une page MONTRABLE (`externalReadiness`, sans la vérification de l'index entier) : sa recherche
/// finie, ou une page non provisoire — ou rien ne viendra plus (échec).
pub fn showable(merged: &Value, failed: bool) -> bool {
    failed || merged["complete"] == true || merged["provisional"] != true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_suite_se_demande_tant_que_l_extension_n_a_pas_fini() {
        assert_eq!(next_cursor(&[]), None);
        assert_eq!(
            next_cursor(&[json!({ "complete": false, "cursor": "c1" })]).as_deref(),
            Some("c1")
        );
        assert_eq!(next_cursor(&[json!({ "complete": true, "cursor": "c1" })]), None);
        assert_eq!(next_cursor(&[json!({ "complete": false, "cursor": null })]), None);
        let full: Vec<Value> = (0..MAX_PAGES)
            .map(|_| json!({ "complete": false, "cursor": "c" }))
            .collect();
        assert_eq!(next_cursor(&full), None, "seize pages au plus");
    }

    #[test]
    fn les_trois_premiers_titres_d_une_page_sure_s_annoncent() {
        let track = |id: &str| json!({ "key": format!("ext:x:{id}"), "external": { "pluginId": "x", "id": id } });
        let merged = json!({ "provisional": false, "tracks": [track("a"), json!({ "key": "jf:1" }), track("b"), track("c"), track("d")] });
        assert_eq!(to_announce(&merged), ["a", "b", "c"]);
        assert!(to_announce(&json!({ "provisional": true, "tracks": [track("a")] })).is_empty());
        assert!(to_announce(&json!({ "tracks": [] })).is_empty());
    }

    #[test]
    fn une_page_provisoire_ne_se_montre_pas_seule() {
        assert!(!showable(&json!({ "complete": false, "provisional": true }), false));
        assert!(showable(&json!({ "complete": false, "provisional": false }), false));
        assert!(showable(&json!({ "complete": true, "provisional": true }), false));
        assert!(
            showable(&json!({ "provisional": true }), true),
            "un échec : plus rien ne viendra"
        );
    }

    #[test]
    fn un_element_de_l_extension_s_ouvre_par_sa_cle() {
        use crate::data::models::{Album, external_id};
        assert_eq!(external_id("ext:demo:al:X"), Some("al:X"));
        assert_eq!(external_id("abc123"), None);
        assert_eq!(external_id("ext:demo:"), None);
        let theirs = Album {
            key: "ext:demo:al:X".into(),
            ..Album::default()
        };
        assert_eq!(theirs.target().as_deref(), Some("ext:demo:al:X"));
        let own = Album {
            key: "jf:1".into(),
            jellyfin_id: Some("1".into()),
            ..Album::default()
        };
        assert_eq!(own.target().as_deref(), Some("1"));
        let card = Album {
            key: "octave-external-playlist:ext:x".into(),
            ..Album::default()
        };
        assert_eq!(
            card.target(),
            None,
            "une playlist de l'extension n'ouvre pas une vue d'album"
        );
    }

    #[test]
    fn la_mise_en_page_du_moteur_se_lit() {
        let layout = Layout::read(&json!({
            "top": { "kind": "playlist", "playlist": { "key": "ext:p", "title": "P", "trackCount": 35 } },
            "sideTracks": [], "tracks": [{ "key": "ext:t", "title": "T", "artists": [] }],
            "albums": [], "artists": [], "libraryPlaylists": [], "externalPlaylists": [], "empty": false }));
        assert!(matches!(&layout.top, Some(Top::Playlist(playlist)) if playlist.track_count == Some(35.0)));
        assert_eq!(layout.tracks.len(), 1);
        assert!(!layout.empty);
    }
}
