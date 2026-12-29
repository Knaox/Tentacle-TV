//! CE QUE LE SYSTÈME REMET À OCTAVE (`tentacle://octave/import`) — `app/octave/import.tsx`, `sharedLinkReaders.ts`,
//! `sharedImport.ts`, `octaveOpenLink.ts` : le texte d'une feuille de partage, ou le lien de la page de partage d'un autre
//! Tentacle. Une sorte de lien, une branche de `read` ; l'écran ouvre ce qu'on lui dit et ne lit rien lui-même.
//!
//! Dans l'ordre : une playlist ou un album à importer ; une sortie Bandcamp ; une page d'Octave (`/octave/open/…`) ; un titre
//! Shazam, que la recherche nomme. Rien de reconnu : la bibliothèque.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::door::{feature, playlist_sharing};
use super::import::address::parse;
use super::import::entry::arriving_share_link;
use super::import::links::{recognize_import_url, recognize_tentacle_share};
use super::js;
use super::mode::paths::{OCTAVE_BASE_PATH, encode_uri_component};
use super::net::capabilities_ready;
use super::releases::model::recognize_link;
use super::search::link::{decoded, find as find_shazam};
use crate::context::CoreContext;
use crate::text::is_js_whitespace;

const TEXT_MAX: usize = 4_096;
const LINK_MAX: usize = 8_192;
const ID_MAX: usize = 200;
const APP_LINK: &str = "tentacle://";
const OPENABLE: [&str; 4] = ["playlist", "album", "artist", "mix"];

#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveArrivalAsk")]
pub struct ArrivalAsk {
    /// `?share=` : le lien qu'une page de partage remet à l'app. Rien ne part sans « Importer ».
    #[serde(default)]
    #[ts(optional)]
    pub share: Option<String>,
    /// `?shared=` : le texte partagé, tel que le système l'a remis. Le partage est le geste.
    #[serde(default)]
    #[ts(optional)]
    pub shared: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveArrival")]
pub enum Arrival {
    /// La feuille d'import d'une playlist, ce lien déjà collé ; `auto_start` : il part aussitôt.
    ImportPlaylist {
        link: String,
        auto_start: bool,
    },
    /// La feuille « Importer une sortie », qui part aussitôt.
    ImportRelease {
        url: String,
    },
    /// Une page d'Octave.
    Open {
        path: String,
    },
    Library,
}

/// Les adresses d'un texte, une par une, sans la ponctuation qui les suit : les apps partagent rarement un lien nu.
fn addresses<'a>(text: &'a str, schemes: &'static [&'static str]) -> impl Iterator<Item = &'a str> {
    let mut rest = js::utf16_prefix(text, TEXT_MAX);
    std::iter::from_fn(move || {
        let lowered = rest.to_ascii_lowercase();
        let at = schemes.iter().filter_map(|scheme| lowered.find(scheme)).min()?;
        let stops = |c: char| is_js_whitespace(c) || matches!(c, '<' | '>' | '"' | '\'' | '«' | '»');
        let found = &rest[at..];
        let end = found.find(stops).unwrap_or(found.len());
        rest = &found[end..];
        Some(found[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '}', '…']))
    })
}

fn import_link(text: &str) -> Option<&str> {
    addresses(text, &["https://", "http://", "spotify:"]).find(|link| recognize_import_url(link).is_some())
}

/// Un caractère hors ASCII s'écrit encodé, comme dans une adresse lue par le système.
fn written(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for c in path.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            out.push_str(&encode_uri_component(c.encode_utf8(&mut [0; 4])));
        }
    }
    out
}

/// La page d'Octave qu'ouvre un lien : quelques pages seulement, jamais une adresse arbitraire. Le serveur du lien ne compte
/// pas : la page s'ouvre toujours sur celui de la session, qui dit ce que le compte voit.
fn page_of(link: &str) -> Option<String> {
    if link.len() > LINK_MAX {
        return None;
    }
    let ours = link
        .get(..APP_LINK.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(APP_LINK));
    let address = if ours {
        parse(&format!("http://{}", &link[APP_LINK.len()..])).filter(|address| address.host == "octave")
    } else {
        parse(link)
    };
    let address = address.filter(|address| !address.has_credentials)?;
    let page = if ours {
        address.path.as_str()
    } else {
        let open = format!("{OCTAVE_BASE_PATH}/open");
        let at = address.path.find(&format!("{open}/"))?;
        &address.path[at + open.len()..]
    };
    let page = page.trim_end_matches('/');
    if page == "/search" {
        let asked = address.param("q").unwrap_or_default().replace('+', " ");
        let asked = decoded(&asked);
        let asked = js::utf16_prefix(asked.trim(), TEXT_MAX);
        return (!asked.is_empty()).then(|| search_path(asked));
    }
    let (kind, id) = page.strip_prefix('/')?.split_once('/')?;
    let id = written(id);
    let known = OPENABLE.contains(&kind) && !id.contains('/') && (1..=ID_MAX).contains(&id.len());
    known.then(|| format!("{OCTAVE_BASE_PATH}/{kind}/{id}"))
}

fn search_path(text: &str) -> String {
    format!("{OCTAVE_BASE_PATH}/search?q={}", encode_uri_component(text))
}

/// Ce que veut dire l'arrivée ; `allowed` : ce compte importe le lien d'un autre Tentacle. PUR.
fn read(ask: &ArrivalAsk, allowed: bool) -> Arrival {
    if let Some(link) = arriving_share_link(ask.share.as_deref(), allowed) {
        return Arrival::ImportPlaylist {
            link,
            auto_start: false,
        };
    }
    let Some(shared) = ask.shared.as_deref().filter(|shared| !shared.is_empty()) else {
        return Arrival::Library;
    };
    let link = import_link(shared);
    if let Some(link) = link.filter(|link| allowed || recognize_tentacle_share(link).is_none()) {
        return Arrival::ImportPlaylist {
            link: link.to_owned(),
            auto_start: true,
        };
    }
    if let Some(release) = recognize_link(shared) {
        return Arrival::ImportRelease { url: release.url };
    }
    if let Some(path) = addresses(shared, &["https://", "http://", "tentacle://"]).find_map(page_of) {
        return Arrival::Open { path };
    }
    if link.is_none() && find_shazam(shared).is_some() {
        return Arrival::Open {
            path: search_path(shared),
        };
    }
    Arrival::Library
}

/// Le lien d'un autre Tentacle demande un droit : app fermée, il arrive avant que le serveur l'ait dit, et on l'attend. Tout le
/// reste se lit sans attendre personne.
pub async fn arrival(context: &CoreContext, ask: &ArrivalAsk) -> Arrival {
    let from_page = ask.share.as_deref().and_then(recognize_tentacle_share);
    let from_text = || import_link(ask.shared.as_deref()?).and_then(recognize_tentacle_share);
    let allowed = if from_page.or_else(from_text).is_some() {
        capabilities_ready(context).await;
        feature(context, "octave.playlistImport") && playlist_sharing(context).await.share_link
    } else {
        false
    };
    read(ask, allowed)
}

#[cfg(test)]
mod tests {
    use super::{Arrival, ArrivalAsk, arrival, page_of, read};
    use crate::host::testing::{TestHost, json_response, path_and_query};
    use serde_json::{Value, json};

    const SHARE: &str = "https://tv.example/octave/share/AbCdEfGhIjKlMnOpQrStUv";

    fn text(shared: &str) -> ArrivalAsk {
        ArrivalAsk {
            shared: Some(shared.to_owned()),
            ..ArrivalAsk::default()
        }
    }

    fn imports(link: &str, auto_start: bool) -> Arrival {
        Arrival::ImportPlaylist {
            link: link.to_owned(),
            auto_start,
        }
    }

    fn opens(path: &str) -> Arrival {
        Arrival::Open { path: path.to_owned() }
    }

    #[test]
    fn a_shared_text_says_what_to_do() {
        let deezer = "https://www.deezer.com/playlist/1234567890";
        let cases = [
            (
                format!("Écoute ma playlist sur Deezer {deezer}."),
                imports(deezer, true),
            ),
            (
                "spotify:album:4aawyAB9vmqN3uQ7FjRGTy".to_owned(),
                imports("spotify:album:4aawyAB9vmqN3uQ7FjRGTy", true),
            ),
            (
                "Un disque https://x.bandcamp.com/album/y?from=embed !".to_owned(),
                Arrival::ImportRelease {
                    url: "https://x.bandcamp.com/album/y".to_owned(),
                },
            ),
            (
                "« Ma liste » https://tv.example/tentacle/octave/open/playlist/abc123.".to_owned(),
                opens("/octave/playlist/abc123"),
            ),
            ("tentacle://octave/album/x1/".to_owned(), opens("/octave/album/x1")),
            ("rien à voir".to_owned(), Arrival::Library),
            ("https://evil.example/x".to_owned(), Arrival::Library),
        ];
        for (shared, wanted) in cases {
            assert_eq!(read(&text(&shared), false), wanted, "{shared}");
        }
        assert_eq!(read(&ArrivalAsk::default(), true), Arrival::Library);
    }

    /// La recherche reçoit le texte ENTIER : le message dit souvent mieux le titre que le lien.
    #[test]
    fn a_shazam_title_goes_to_the_search_with_its_message() {
        let shared = "I used Shazam to discover Numb by Linkin Park. https://www.shazam.com/track/42/numb";
        let Arrival::Open { path } = read(&text(shared), false) else {
            panic!("une page");
        };
        assert_eq!(
            path,
            "/octave/search?q=I%20used%20Shazam%20to%20discover%20Numb%20by%20Linkin%20Park.%20https%3A%2F%2Fwww.shazam.com%2Ftrack%2F42%2Fnumb"
        );
    }

    #[test]
    fn only_a_few_pages_open_by_a_link() {
        let opened = |link: &str| page_of(link);
        assert_eq!(
            opened("https://tv.example/octave/open/search?q=daft+punk%20live").as_deref(),
            Some("/octave/search?q=daft%20punk%20live")
        );
        assert_eq!(
            opened("https://tv.example/octave/open/artist/ext:p:1").as_deref(),
            Some("/octave/artist/ext:p:1")
        );
        for closed in [
            "https://tv.example/octave/open/settings",
            "https://tv.example/octave/open/playlist",
            "https://tv.example/octave/open/playlist/a/b",
            "https://tv.example/octave/open/search",
            "https://tv.example/octave/playlist/x",
            "https://user:pw@tv.example/octave/open/playlist/x",
            "tentacle://quick-connect/album/x",
            "tentacle://octave/account",
        ] {
            assert_eq!(opened(closed), None, "{closed}");
        }
    }

    #[test]
    fn another_tentacle_needs_the_right_to_share() {
        let from_page = ArrivalAsk {
            share: Some(SHARE.to_owned()),
            ..ArrivalAsk::default()
        };
        assert_eq!(read(&from_page, true), imports(SHARE, false));
        assert_eq!(read(&from_page, false), Arrival::Library);
        assert_eq!(read(&text(SHARE), true), imports(SHARE, true));
        assert_eq!(read(&text(SHARE), false), Arrival::Library);
    }

    /// L'app fermée : la question part avant que le serveur ait dit ce qu'il sait faire. Elle l'attend, au lieu de dire non.
    #[test]
    fn the_right_is_waited_for() {
        for (right, wanted) in [(true, "importPlaylist"), (false, "library")] {
            let host = TestHost::with_server_session();
            let capabilities = [
                "music.library",
                "music.playlistImport",
                "music.playlistShare",
                "share.publicRight",
            ];
            let config =
                json!({ "version": "1.60.0", "features": { "music": true }, "capabilities": capabilities }).to_string();
            host.http.handle(move |request| {
                let body = match path_and_query(&request.url) {
                    "/api/config" => config.clone(),
                    "/api/share/access" => json!({ "publicSharing": right }).to_string(),
                    _ => return None,
                };
                Some(Ok(json_response(200, &body)))
            });
            let told: Value = host.ask(json!({ "domain": "octave", "type": "arrival", "share": SHARE }));
            assert_eq!(told["data"]["kind"], wanted, "{told}");
            // Un lien que personne ne garde ne demande rien au serveur.
            let ask = text("https://www.deezer.com/playlist/1234567890");
            let quiet = TestHost::with_server_session();
            let context = quiet.context();
            let before = quiet.http.requests().len();
            let told = quiet.block_on(async move { arrival(&context, &ask).await });
            assert!(matches!(told, Arrival::ImportPlaylist { auto_start: true, .. }));
            assert_eq!(quiet.http.requests().len(), before, "rien n'est demandé");
        }
    }
}
