//! Les SONDES d'un échec de lecture, leur part pure (`problems/diagnose.ts`, shared) : quand sonder
//! le flux et le fichier source, comment suivre une liste HLS jusqu'à son premier segment, et ce que
//! leurs réponses ajoutent à l'échec brut. La requête elle-même (un octet, `Range: bytes=0-0`) est
//! faite par la plateforme ; elle ne part qu'à l'échec, jamais en lecture normale.

use super::raw::{RawProblem, Reachability, StreamProbe, is};
use crate::playback::recovery::{PlaybackFailureKind as Kind, PlaybackFailureMarker as Marker, PlaybackFailureTarget};
use crate::text::js_trim;

/// Le délai d'une sonde du flux (`STREAM_PROBE_TIMEOUT_MS`).
pub const STREAM_PROBE_TIMEOUT_MS: u64 = 5000;
/// Les listes HLS suivies au plus avant de conclure que le flux répond (maître → variante → segment).
pub const STREAM_PROBE_DEPTH: usize = 3;

/// `shouldProbeStream` : le moteur n'a rien dit de décisif sur le flux.
pub fn should_probe_stream(raw: &RawProblem) -> bool {
    if is(raw.local) {
        return false;
    }
    // Le moteur lui-même est en panne : le flux n'a rien à en dire, et l'attendre retarderait le
    // lecteur de secours.
    if raw.marker == Some(Marker::EngineFailed) {
        return false;
    }
    // Un 403 du flux : la sonde lit son corps, qui dit si ce sont les droits de lecture du compte.
    if raw.status == Some(403.0) && raw.refusal.is_none() {
        return true;
    }
    if raw.status.is_some_and(|status| status > 0.0) {
        return false;
    }
    matches!(raw.kind, None | Some(Kind::Network | Kind::Timeout | Kind::NotFound))
}

/// `shouldProbeSource` : seul le fichier source dit qu'il manque sur le disque du serveur.
pub fn should_probe_source(raw: &RawProblem) -> bool {
    !is(raw.local) && raw.status != Some(401.0) && raw.status != Some(403.0) && raw.marker != Some(Marker::EngineFailed)
}

/// La fin du schéma d'une adresse absolue (`/^[a-z][a-z0-9+.-]*:/i`), deux-points compris.
fn scheme_end(url: &str) -> Option<usize> {
    let bytes = url.as_bytes();
    if !bytes.first()?.is_ascii_alphabetic() {
        return None;
    }
    let length = bytes
        .iter()
        .take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'.' | b'-'))
        .count();
    (bytes.get(length) == Some(&b':')).then_some(length + 1)
}

/// L'origine d'une adresse (`/^([a-z][a-z0-9+.-]*:)\/\/[^/?#]+/i`) : (`scheme:`, `scheme://hôte`).
fn origin_of(url: &str) -> Option<(&str, &str)> {
    let scheme = scheme_end(url)?;
    if !url[scheme..].starts_with("//") {
        return None;
    }
    let host = scheme + 2;
    let length: usize = url[host..]
        .chars()
        .take_while(|c| !matches!(c, '/' | '?' | '#'))
        .map(char::len_utf8)
        .sum();
    (length > 0).then(|| (&url[..scheme], &url[..host + length]))
}

/// `resolvePlaylistEntry` : une entrée d'une liste HLS, rendue absolue par rapport à la liste.
pub fn resolve_playlist_entry(entry: &str, base: &str) -> String {
    if scheme_end(entry).is_some_and(|end| entry[end..].starts_with("//")) {
        return entry.to_owned();
    }
    let Some((scheme, origin)) = origin_of(base) else {
        return entry.to_owned();
    };
    if entry.starts_with("//") {
        return format!("{scheme}{entry}");
    }
    if entry.starts_with('/') {
        return format!("{origin}{entry}");
    }
    let path = base.split(['?', '#']).next().unwrap_or_default();
    let directory = path.rfind('/').map_or("", |slash| &path[..=slash]);
    format!("{directory}{entry}")
}

/// `firstPlaylistEntry` : la première entrée (une ligne qui n'est ni vide ni un commentaire).
pub fn first_playlist_entry(playlist: &str, playlist_url: &str) -> Option<String> {
    playlist
        .split('\n')
        .map(js_trim)
        .find(|entry| !entry.is_empty() && !entry.starts_with('#'))
        .map(|entry| resolve_playlist_entry(entry, playlist_url))
}

/// Une réponse de la sonde est-elle une liste HLS ? Son adresse (`/\.m3u8(\?|$)/i`) ou son type
/// (`/mpegurl/i`).
pub fn is_playlist(url: &str, content_type: Option<&str>) -> bool {
    let url = url.to_ascii_lowercase();
    let by_url = url
        .match_indices(".m3u8")
        .any(|(at, found)| matches!(url.as_bytes().get(at + found.len()), None | Some(b'?')));
    by_url || content_type.is_some_and(|kind| kind.to_ascii_lowercase().contains("mpegurl"))
}

/// `withProbes` : ce que les sondes ajoutent à l'échec brut.
pub fn with_probes(
    raw: &RawProblem,
    reachability: Option<Reachability>,
    stream: Option<&StreamProbe>,
    source: Option<&StreamProbe>,
) -> RawProblem {
    let mut next = raw.clone();
    if let Some(reachability) = reachability {
        next.reachability = Some(reachability);
    }
    if source.is_some_and(|source| matches!(source.status, Some(404.0 | 410.0))) {
        next.source_missing = Some(true);
    }
    let Some(stream) = stream else { return next };
    // Le refus vient du FLUX : un 500 y est une conversion, un 404 un fichier.
    if let Some(refusal) = stream.refusal {
        next.refusal = Some(refusal);
    }
    if let Some(status) = stream.status {
        next.status = Some(status);
        next.target = Some(PlaybackFailureTarget::Stream);
    } else if is(stream.answered) {
        next.stream_answered = Some(true);
    } else if stream.kind.is_some() && next.kind.is_none() {
        next.kind = stream.kind;
    }
    next
}
