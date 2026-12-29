//! UN LIEN SHAZAM dans la recherche — `music/shazamLink.ts`, `useSharedTrackSearch.ts` : collé, ou arrivé par la feuille de
//! partage du téléphone, il devient la recherche de SON titre. Le serveur nomme le titre (`music.sharedLinks`) ; sans lui, ou
//! s'il échoue, ce que le texte dit déjà : le message de Shazam, sinon le nom écrit dans l'adresse. Une liste FERMÉE d'hôtes.

use serde_json::Value;

use crate::context::CoreContext;
use crate::octave::import::address::parse;
use crate::octave::js;
use crate::text::{is_js_whitespace, js_trim};

const TEXT_MAX: usize = 4_096;
const TITLE_MAX: usize = 160;
const ARTIST_MAX: usize = 120;
const ROUTE: &str = "/api/music/links/track";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::octave) struct ShazamLink {
    pub url: String,
    /// Le nom écrit dans l'adresse d'un titre ; un lien court n'en a pas.
    slug: Option<String>,
}

fn lang_prefix(part: &str) -> bool {
    let two = |text: &str| text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_alphabetic());
    match part.split_once('-') {
        Some((a, b)) => two(a) && two(b),
        None => two(part),
    }
}

/// « %20 » et compagnie ; un texte mal formé reste tel quel.
pub(in crate::octave) fn decoded(part: &str) -> String {
    let bytes = part.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let Some(byte) = part
                .get(at + 1..at + 3)
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
            else {
                return part.to_owned();
            };
            out.push(byte);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| part.to_owned())
}

/// Un seul lien ; `None` pour tout autre hôte ou chemin.
fn recognize(candidate: &str) -> Option<ShazamLink> {
    let address = parse(candidate).filter(|address| !address.has_credentials)?;
    let parts = address.segments();
    let url = js_trim(candidate).to_owned();
    match address.host.as_str() {
        "shazam.com" | "www.shazam.com" => {
            let parts = match parts.as_slice() {
                [lang, rest @ ..] if lang_prefix(lang) => rest,
                all => all,
            };
            let (kind, id, slug) = match parts {
                [kind, id] => (kind, id, None),
                [kind, id, slug] => (kind, id, Some(decoded(slug))),
                _ => return None,
            };
            let known = kind.eq_ignore_ascii_case("track") || kind.eq_ignore_ascii_case("song");
            let digits = (1..=15).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_digit());
            (known && digits).then_some(ShazamLink {
                url,
                slug: slug.filter(|slug| !slug.is_empty()),
            })
        }
        "shz.am" | "www.shz.am" => {
            let [code] = parts.as_slice() else { return None };
            let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
            ((1..=40).contains(&code.len()) && code.bytes().all(word)).then_some(ShazamLink { url, slug: None })
        }
        _ => None,
    }
}

/// Où commence la prochaine adresse (`https?://`, sans casse).
fn next_url(text: &str) -> Option<usize> {
    let lowered = text.to_ascii_lowercase();
    match (lowered.find("https://"), lowered.find("http://")) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// Le premier lien Shazam d'un texte : les apps partagent rarement un lien nu.
pub(in crate::octave) fn find(text: &str) -> Option<ShazamLink> {
    let mut rest = js::utf16_prefix(text, TEXT_MAX);
    while let Some(at) = next_url(rest) {
        rest = &rest[at..];
        let stops = |c: char| is_js_whitespace(c) || matches!(c, '<' | '>' | '"' | '\'' | '«' | '»');
        let end = rest.find(stops).unwrap_or(rest.len());
        let candidate = rest[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '}', '…']);
        if let Some(link) = recognize(candidate) {
            return Some(link);
        }
        rest = &rest[end.max(1)..];
    }
    None
}

/// Espaces resserrés.
fn clean(text: &str) -> String {
    text.split(is_js_whitespace)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// La recherche d'un titre et de son artiste : l'artiste en second, Octave classe mieux ainsi (`trackQueryOf`).
fn query_of(title: &str, artist: Option<&str>) -> Option<String> {
    let title = js::utf16_prefix(&clean(title), TITLE_MAX).to_owned();
    let artist = artist
        .map(|artist| js::utf16_prefix(&clean(artist), ARTIST_MAX).to_owned())
        .unwrap_or_default();
    match (title.is_empty(), artist.is_empty()) {
        (true, _) => None,
        (_, true) => Some(title),
        _ => Some(format!("{title} {artist}")),
    }
}

/// Un message que Shazam écrit.
struct Message {
    /// Ce qui précède le titre.
    openings: &'static [&'static str],
    /// Ce qui le sépare de l'artiste.
    separators: &'static [&'static str],
    /// Ce qui suit l'artiste ; vide : une adresse, ou la fin du texte.
    endings: &'static [&'static str],
}

const MESSAGES: [Message; 3] = [
    Message {
        openings: &["shazam to discover"],
        separators: &["by"],
        endings: &[],
    },
    Message {
        openings: &["pour découvrir", "pour decouvrir"],
        separators: &["de", "par"],
        endings: &[],
    },
    Message {
        openings: &["découvert", "decouvert"],
        separators: &["de", "par"],
        endings: &["avec shazam", "grâce à shazam", "grace a shazam", "sur shazam"],
    },
];

fn unquoted(text: &str) -> &str {
    text.trim_start_matches(['«', '"', '“'])
        .trim_end_matches(['»', '"', '”'])
}

/// Le titre et l'artiste du MESSAGE qui accompagne le lien (`shazamShareTextQuery`).
fn from_message(text: &str) -> Option<String> {
    // Les adresses ne sont pas du message ; un espace vaut n'importe quel blanc.
    let head = js::utf16_prefix(text, TEXT_MAX);
    let head = clean(&head[..next_url(head).unwrap_or(head.len())]);
    let lowered = head.to_lowercase();
    // Une lettre qui change de longueur en minuscule décalerait les places : le message n'est pas lu.
    if lowered.len() != head.len() {
        return None;
    }
    for message in MESSAGES {
        let openings = message.openings.iter();
        let Some(start) = openings
            .filter_map(|opening| lowered.find(opening).map(|at| at + opening.len()))
            .min()
        else {
            continue;
        };
        let after = message
            .endings
            .iter()
            .filter_map(|ending| lowered[start..].find(ending))
            .min();
        let end = match after {
            Some(at) => start + at,
            None if message.endings.is_empty() => head.len(),
            None => continue,
        };
        let (body, folded) = (&head[start..end], &lowered[start..end]);
        let Some((at, len)) = message
            .separators
            .iter()
            .filter_map(|word| {
                let word = format!(" {word} ");
                folded.find(&word).map(|at| (at, word.len()))
            })
            .min()
        else {
            continue;
        };
        let title = unquoted(js_trim(&body[..at]));
        let artist = js_trim(&body[at + len..]);
        let artist = unquoted(artist.strip_suffix('.').unwrap_or(artist));
        if let Some(query) = query_of(title, Some(artist)).filter(|_| !title.is_empty()) {
            return Some(query);
        }
    }
    None
}

/// Ce que l'appareil sait seul d'un texte partagé (`localSharedTrackQuery`).
pub(super) fn local(text: &str, link: &ShazamLink) -> Option<String> {
    from_message(text).or_else(|| {
        let slug = link.slug.as_deref()?;
        query_of(&slug.replace(['-', '_', '+'], " "), None)
    })
}

/// Le titre à chercher à la place du lien ; `None` : aucun.
pub(super) async fn named(context: &CoreContext, text: &str, link: &ShazamLink) -> Option<String> {
    // Un lien vers l'app fermée arrive avant que le serveur ait dit ce qu'il sait faire.
    crate::octave::net::capabilities_ready(context).await;
    if context.capabilities.server_has("music.sharedLinks")
        && let Ok(server) = context.tentacle()
        && let Ok(told) = server.get_with::<Value>(ROUTE, &[("url", &link.url)]).await
        && let Some(query) = told["query"].as_str().filter(|query| !query.is_empty())
    {
        return Some(query.to_owned());
    }
    local(text, link)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_link_is_recognized_and_nothing_else() {
        let slug = |url: &str| recognize(url).map(|link| link.slug);
        assert_eq!(
            slug("https://www.shazam.com/track/20066955/blinding-lights"),
            Some(Some("blinding-lights".to_owned()))
        );
        assert_eq!(
            slug("https://shazam.com/fr-fr/song/123/ma-chanson?referrer=share"),
            Some(Some("ma-chanson".to_owned()))
        );
        assert_eq!(slug("https://www.shazam.com/track/42"), Some(None));
        assert_eq!(slug("https://shz.am/t20066955"), Some(None));
        for other in [
            "https://evil.com/track/1/x",
            "https://www.shazam.com/artist/1/x",
            "https://user:pw@www.shazam.com/track/1/x",
            "ftp://www.shazam.com/track/1",
            "pas un lien",
        ] {
            assert_eq!(recognize(other), None, "{other}");
        }
    }

    #[test]
    fn the_message_names_the_title_then_the_address_does() {
        let said = |text: &str| local(text, &find(text).expect("un lien"));
        assert_eq!(
            said("I used Shazam to discover Blinding Lights by The Weeknd. https://www.shazam.com/track/20066955/blinding-lights.").as_deref(),
            Some("Blinding Lights The Weeknd")
        );
        assert_eq!(
            said("J'ai utilisé Shazam pour découvrir Alors on danse de Stromae. https://www.shazam.com/track/1/x")
                .as_deref(),
            Some("Alors on danse Stromae")
        );
        assert_eq!(
            said("J’ai découvert « Désenchantée » de Mylène Farmer avec Shazam https://shz.am/t1").as_deref(),
            Some("Désenchantée Mylène Farmer")
        );
        assert_eq!(
            said("https://www.shazam.com/track/1/blinding-lights").as_deref(),
            Some("blinding lights")
        );
        assert_eq!(said("https://shz.am/t1"), None);
        assert!(find("daft punk").is_none());
    }
}
