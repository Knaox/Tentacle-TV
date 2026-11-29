//! La liste de lecture HLS d'un transcodage de Jellyfin (`main.m3u8`).
//!
//! Pour un titre entier (VOD), Jellyfin rend TOUS les segments d'emblée,
//! avant d'avoir rien transcodé : c'est ce qui permet de les demander un à
//! un, et de reprendre au premier qui manque. On n'en lit que ce qu'il faut :
//! le segment d'initialisation (`#EXT-X-MAP`, fMP4), les segments et leur
//! durée (`#EXTINF`), la fin (`#EXT-X-ENDLIST`).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlsSegment {
    /// Tel que la liste l'écrit : relatif à elle, le plus souvent.
    pub uri: String,
    pub duration_s: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlsMediaPlaylist {
    /// Le segment d'initialisation (fMP4) ; absent en MPEG-TS.
    pub init_uri: Option<String>,
    pub segments: Vec<HlsSegment>,
    /// `#EXT-X-ENDLIST` : la liste est complète (un titre entier).
    pub ended: bool,
}

/// Pourquoi une liste ne sert pas. Liste fermée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HlsError {
    /// Pas une liste HLS (`#EXTM3U` absent).
    NotAPlaylist,
    /// Une liste MAÎTRESSE (variantes) : il faut celle des médias.
    MasterPlaylist,
    /// Aucun segment, ou liste encore ouverte : rien à reprendre sûrement.
    Incomplete,
}

/// La valeur d'un attribut `NOM="valeur"` (ou `NOM=valeur`) d'une ligne de balise.
fn attribute<'a>(attributes: &'a str, name: &str) -> Option<&'a str> {
    let start = attributes.find(&format!("{name}="))? + name.len() + 1;
    let rest = &attributes[start..];
    match rest.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => rest.split(',').next(),
    }
}

/// Lit une liste des médias. Tolère les fins de ligne `\r\n` et les lignes vides.
pub fn parse_media_playlist(text: &str) -> Result<HlsMediaPlaylist, HlsError> {
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    if lines.next() != Some("#EXTM3U") {
        return Err(HlsError::NotAPlaylist);
    }
    let mut playlist = HlsMediaPlaylist::default();
    let mut pending_duration: Option<f64> = None;
    for line in lines {
        if line.starts_with("#EXT-X-STREAM-INF") {
            return Err(HlsError::MasterPlaylist);
        }
        if let Some(attributes) = line.strip_prefix("#EXT-X-MAP:") {
            playlist.init_uri = attribute(attributes, "URI").map(str::to_owned);
        } else if let Some(info) = line.strip_prefix("#EXTINF:") {
            // « 6.000000, titre » : la durée est avant la virgule.
            pending_duration = info.split(',').next().and_then(|value| value.trim().parse().ok());
        } else if line == "#EXT-X-ENDLIST" {
            playlist.ended = true;
        } else if !line.starts_with('#') {
            playlist.segments.push(HlsSegment {
                uri: line.to_owned(),
                duration_s: pending_duration.take().unwrap_or(0.0),
            });
        }
    }
    if playlist.segments.is_empty() || !playlist.ended {
        return Err(HlsError::Incomplete);
    }
    Ok(playlist)
}

/// L'adresse d'un segment : son URI résolue contre celle de la liste.
/// Trois formes : absolue (`https://…`), depuis la racine (`/Videos/…`),
/// relative au dossier de la liste (`hls1/main/0.mp4?…` — le cas de Jellyfin).
pub fn resolve_uri(playlist_url: &str, uri: &str) -> String {
    if uri.contains("://") {
        return uri.to_owned();
    }
    // La requête de la liste ne fait pas partie de son dossier.
    let without_query = playlist_url.split(['?', '#']).next().unwrap_or(playlist_url);
    let scheme_end = without_query.find("://").map_or(0, |index| index + 3);
    let path_start = without_query[scheme_end..]
        .find('/')
        .map_or(without_query.len(), |index| scheme_end + index);
    if uri.starts_with('/') {
        return format!("{}{uri}", &without_query[..path_start]);
    }
    let directory_end = without_query.rfind('/').filter(|index| *index >= path_start);
    match directory_end {
        Some(index) => format!("{}/{uri}", &without_query[..index]),
        None => format!("{without_query}/{uri}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La forme que rend Jellyfin 10.11 pour un transcodage en fMP4 (adresse
    /// et identifiants remplacés).
    const JELLYFIN_VOD: &str = "#EXTM3U\r\n#EXT-X-PLAYLIST-TYPE:VOD\r\n#EXT-X-VERSION:7\r\n#EXT-X-TARGETDURATION:6\r\n#EXT-X-MEDIA-SEQUENCE:0\r\n#EXT-X-MAP:URI=\"hls1/main/-1.mp4?DeviceId=tentacle-dl-0000aaaa&MediaSourceId=0123456789abcdef0123456789abcdef&VideoCodec=h264\"\r\n#EXTINF:6.000000, nodesc\r\nhls1/main/0.mp4?DeviceId=tentacle-dl-0000aaaa&runtimeTicks=0&actualSegmentLengthTicks=60000000\r\n#EXTINF:6.000000, nodesc\r\nhls1/main/1.mp4?DeviceId=tentacle-dl-0000aaaa&runtimeTicks=60000000&actualSegmentLengthTicks=60000000\r\n#EXTINF:2.502000, nodesc\r\nhls1/main/2.mp4?DeviceId=tentacle-dl-0000aaaa&runtimeTicks=120000000&actualSegmentLengthTicks=25020000\r\n#EXT-X-ENDLIST\r\n";

    #[test]
    fn it_reads_the_init_segment_the_segments_and_the_end() {
        let playlist = parse_media_playlist(JELLYFIN_VOD).expect("une liste complète");
        assert!(
            playlist
                .init_uri
                .as_deref()
                .is_some_and(|uri| uri.starts_with("hls1/main/-1.mp4?"))
        );
        assert_eq!(playlist.segments.len(), 3);
        assert!(playlist.segments[1].uri.starts_with("hls1/main/1.mp4?"));
        assert_eq!(playlist.segments[2].duration_s, 2.502);
        assert!(playlist.ended);
    }

    #[test]
    fn what_cannot_be_resumed_safely_is_refused() {
        assert_eq!(parse_media_playlist("<html>"), Err(HlsError::NotAPlaylist));
        assert_eq!(parse_media_playlist(""), Err(HlsError::NotAPlaylist));
        let master = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=4160000\nmain.m3u8?x=1\n";
        assert_eq!(parse_media_playlist(master), Err(HlsError::MasterPlaylist));
        // Une liste encore ouverte (direct en cours) ou vide.
        let open = "#EXTM3U\n#EXTINF:6.0,\nhls1/main/0.mp4\n";
        assert_eq!(parse_media_playlist(open), Err(HlsError::Incomplete));
        assert_eq!(
            parse_media_playlist("#EXTM3U\n#EXT-X-ENDLIST\n"),
            Err(HlsError::Incomplete)
        );
    }

    #[test]
    fn a_segment_uri_resolves_against_the_playlist_folder_never_its_query() {
        let playlist = "https://jellyfin.test/sous/Videos/abc/main.m3u8?deviceId=x&path=a/b";
        assert_eq!(
            resolve_uri(playlist, "hls1/main/0.mp4?a=1"),
            "https://jellyfin.test/sous/Videos/abc/hls1/main/0.mp4?a=1"
        );
        assert_eq!(
            resolve_uri(playlist, "/Videos/abc/hls1/main/0.mp4"),
            "https://jellyfin.test/Videos/abc/hls1/main/0.mp4"
        );
        assert_eq!(
            resolve_uri(playlist, "https://autre.test/s.mp4"),
            "https://autre.test/s.mp4"
        );
        assert_eq!(
            resolve_uri("https://jellyfin.test", "s.mp4"),
            "https://jellyfin.test/s.mp4"
        );
    }
}
