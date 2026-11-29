//! Les LIENS d'import reconnus — `shared/music/musicImport.ts` (`recognizeImportUrl`,
//! `recognizeTentacleShare`) : une liste FERMÉE d'hôtes, rien d'autre n'est jamais lu. Pour chaque lien :
//! sa source, playlist / album / lien court, l'identifiant chez la source et le lien canonique.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::address::{Address, parse};

/// La longueur maximale d'un lien (`MUSIC_IMPORT_LIMITS.url`).
pub const MAX_URL: usize = 2_048;
pub const TENTACLE_SHARE_PATH: &str = "/octave/share/";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct RecognizedImportUrl {
    /// `spotify` · `apple` · `deezer` · `youtube` · `tentacle`.
    pub source: String,
    /// `playlist` · `album` · `short`.
    pub kind: String,
    pub id: String,
    pub url: String,
}

fn recognized(source: &str, kind: &str, id: &str, url: String) -> Option<RecognizedImportUrl> {
    Some(RecognizedImportUrl {
        source: source.to_owned(),
        kind: kind.to_owned(),
        id: id.to_owned(),
        url,
    })
}

fn all(text: &str, min: usize, max: usize, allowed: impl Fn(char) -> bool) -> bool {
    let count = text.chars().count();
    (min..=max).contains(&count) && text.chars().all(allowed)
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

fn spotify_id(id: &str) -> bool {
    all(id, 10, 40, |c| c.is_ascii_alphanumeric())
}

fn apple_id(id: &str) -> bool {
    match id.strip_prefix("pl.") {
        Some(rest) => all(rest, 8, 64, |c| c.is_ascii_alphanumeric() || c == '-'),
        None => all(id, 3, 20, |c| c.is_ascii_digit()),
    }
}

fn spotify_of(input: &str, url: Option<&Address>) -> Option<RecognizedImportUrl> {
    let uri = input.trim().strip_prefix("spotify:").and_then(|rest| {
        let (kind, id) = rest.split_once(':')?;
        (matches!(kind, "playlist" | "album") && !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric()))
            .then_some((kind, id))
    });
    let parts: Vec<&str> = match url.filter(|url| url.host == "open.spotify.com") {
        Some(url) => {
            let is_intl = |part: &str| {
                part.len() > 5
                    && part[..5].eq_ignore_ascii_case("intl-")
                    && part[5..].chars().all(|c| c.is_ascii_alphabetic() || c == '-')
            };
            url.segments()
                .into_iter()
                .filter(|part| !is_intl(part) && *part != "embed")
                .collect()
        }
        None => Vec::new(),
    };
    let (kind, id) = uri.or_else(|| Some((*parts.first()?, *parts.get(1)?)))?;
    if !matches!(kind, "playlist" | "album") || !spotify_id(id) {
        return None;
    }
    recognized("spotify", kind, id, format!("https://open.spotify.com/{kind}/{id}"))
}

fn apple_of(url: &Address) -> Option<RecognizedImportUrl> {
    if url.host != "music.apple.com" && url.host != "embed.music.apple.com" {
        return None;
    }
    let parts = url.segments();
    let at = parts.iter().position(|part| *part == "playlist" || *part == "album")?;
    let kind = parts[at];
    let id = *parts.last()?;
    let storefront = parts
        .first()
        .filter(|first| first.len() == 2 && first.chars().all(|c| c.is_ascii_lowercase()))
        .copied()
        .unwrap_or("us");
    if !apple_id(id) || (kind == "playlist") != id.starts_with("pl.") {
        return None;
    }
    let slug = if parts.len() - at > 2 {
        format!("{}/", parts[at + 1])
    } else {
        String::new()
    };
    recognized(
        "apple",
        kind,
        id,
        format!("https://music.apple.com/{storefront}/{kind}/{slug}{id}"),
    )
}

fn deezer_of(url: &Address) -> Option<RecognizedImportUrl> {
    if url.host != "www.deezer.com" && url.host != "deezer.com" {
        return None;
    }
    // Les segments de langue (`fr`, `en-gb`) ne comptent pas.
    let language = |part: &str| {
        let letters = |text: &str| text.len() == 2 && text.chars().all(|c| c.is_ascii_alphabetic());
        match part.split_once('-') {
            Some((a, b)) => letters(a) && letters(b),
            None => letters(part),
        }
    };
    let parts: Vec<&str> = url.segments().into_iter().filter(|part| !language(part)).collect();
    let (kind, id) = (*parts.first()?, *parts.get(1)?);
    if !matches!(kind, "playlist" | "album") || !all(id, 1, 20, |c| c.is_ascii_digit()) {
        return None;
    }
    recognized("deezer", kind, id, format!("https://www.deezer.com/{kind}/{id}"))
}

fn youtube_of(url: &Address) -> Option<RecognizedImportUrl> {
    if !["music.youtube.com", "www.youtube.com", "youtube.com", "m.youtube.com"].contains(&url.host.as_str()) {
        return None;
    }
    let browse = url
        .path
        .strip_prefix("/browse/VL")
        .filter(|id| !id.is_empty() && id.chars().all(word));
    let id = url.param("list").or(browse)?;
    if !all(id, 10, 64, word) {
        return None;
    }
    recognized(
        "youtube",
        "playlist",
        id,
        format!("https://music.youtube.com/playlist?list={id}"),
    )
}

/// Un lien de partage d'une playlist d'un autre Tentacle (`/octave/share/<jeton de 22>`).
pub fn recognize_tentacle_share(input: &str) -> Option<RecognizedImportUrl> {
    let url = parse(input).filter(|url| !url.has_credentials)?;
    let at = url.path.rfind(TENTACLE_SHARE_PATH)?;
    let token = url.path[at + TENTACLE_SHARE_PATH.len()..].trim_end_matches('/');
    if !all(token, 22, 22, word) {
        return None;
    }
    let prefix = &url.path[..at];
    recognized(
        "tentacle",
        "playlist",
        token,
        format!("{}{prefix}{TENTACLE_SHARE_PATH}{token}", url.origin()),
    )
}

/// Les liens COURTS : leur hôte dit la source, le serveur les résout.
fn short_source(host: &str) -> Option<&'static str> {
    match host {
        "spotify.link" => Some("spotify"),
        "link.deezer.com" | "deezer.page.link" => Some("deezer"),
        _ => None,
    }
}

/// Un lien collé : sa source et son identifiant ; `None` s'il n'est pas reconnu.
pub fn recognize_import_url(input: &str) -> Option<RecognizedImportUrl> {
    if input.encode_utf16().count() > MAX_URL {
        return None;
    }
    let url = parse(input);
    let spotify = spotify_of(input, url.as_ref());
    let Some(url) = url.filter(|_| spotify.is_none()) else {
        return spotify;
    };
    if let Some(source) = short_source(&url.host) {
        let code = url.segments().last().copied().unwrap_or("");
        return all(code, 3, 64, word)
            .then(|| recognized(source, "short", code, format!("https://{}{}", url.host, url.path)))
            .flatten();
    }
    apple_of(&url)
        .or_else(|| deezer_of(&url))
        .or_else(|| youtube_of(&url))
        .or_else(|| recognize_tentacle_share(input))
}
