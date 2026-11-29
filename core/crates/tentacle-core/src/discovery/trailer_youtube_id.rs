//! L'identifiant YouTube d'une adresse de bande-annonce — portage à
//! l'identique de `parseYouTubeId` (`packages/shared/src/trailers/trailerList.ts`).
//! Formes lues : `watch?v=`, `youtu.be/`, `embed/`, `v/`, `shorts/`, et le
//! format déprécié des NFO (`plugin://plugin.video.youtube/play/?video_id=ID`).

const WATCH_MARKER: &str = "youtube.com/watch?";
const ID_LENGTH: usize = 11;

/// `[\w-]` de JavaScript (sans drapeau `u`).
fn id_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

/// Onze caractères d'identifiant au début de `text`.
fn id_at(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    (bytes.len() >= ID_LENGTH && bytes[..ID_LENGTH].iter().copied().all(id_byte)).then(|| &text[..ID_LENGTH])
}

/// La première occurrence de `marker` suivie d'un identifiant (`text.match(/marker([\w-]{11})/)`).
fn id_after(text: &str, marker: &str) -> Option<String> {
    text.match_indices(marker)
        .find_map(|(at, _)| id_at(&text[at + marker.len()..]))
        .map(str::to_owned)
}

/// `v=ID` à cette position exacte de la ligne (`videoParamAt`).
fn video_param_at(line: &str, at: usize) -> Option<&str> {
    line.get(at..)?.strip_prefix("v=").and_then(id_at)
}

/// L'identifiant d'un lien `youtube.com/watch?…v=ID` (`watchVideoId`) : sur la
/// première ligne qui réussit, le DERNIER `&v=` valide après le premier repère,
/// sinon un `v=` juste après un repère.
fn watch_video_id(url: &str) -> Option<String> {
    for line in url.split(['\n', '\r', '\u{2028}', '\u{2029}']) {
        let Some(first) = line.find(WATCH_MARKER) else {
            continue;
        };
        let query_start = first + WATCH_MARKER.len();
        let mut end = line.len();
        while let Some(amp) = line[..end].rfind("&v=") {
            if amp < query_start {
                break;
            }
            if let Some(id) = video_param_at(line, amp + 1) {
                return Some(id.to_owned());
            }
            // `lastIndexOf("&v=", amp - 1)` : une occurrence qui commence avant celle-ci.
            end = amp + 2;
        }
        for (at, _) in line.match_indices(WATCH_MARKER) {
            if let Some(id) = video_param_at(line, at + WATCH_MARKER.len()) {
                return Some(id.to_owned());
            }
        }
    }
    None
}

/// L'identifiant de la vidéo d'une adresse de bande-annonce distante ; `None`
/// si ce n'est pas une adresse YouTube reconnue.
pub fn parse_youtube_id(url: Option<&str>) -> Option<String> {
    let url = url.filter(|url| !url.is_empty())?;
    first_plugin_id(url).or_else(|| watch_video_id(url)).or_else(|| {
        [
            "youtu.be/",
            "youtube.com/embed/",
            "youtube.com/v/",
            "youtube.com/shorts/",
        ]
        .iter()
        .find_map(|marker| id_after(url, marker))
    })
}

/// `url.match(/[?&]video_id=([\w-]{11})/)` : la première occurrence, de l'une
/// ou l'autre forme, que suit un identifiant.
fn first_plugin_id(url: &str) -> Option<String> {
    let mut found: Vec<(usize, &str)> = Vec::new();
    for marker in ["?video_id=", "&video_id="] {
        for (at, _) in url.match_indices(marker) {
            if let Some(id) = id_at(&url[at + marker.len()..]) {
                found.push((at, id));
            }
        }
    }
    found.into_iter().min().map(|(_, id)| id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(url: &str) -> Option<String> {
        parse_youtube_id(Some(url))
    }

    #[test]
    fn every_known_shape_gives_the_video() {
        let expected = Some("dQw4w9WgXcQ".to_owned());
        for url in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com/watch?feature=share&v=dQw4w9WgXcQ&t=3",
            "https://youtu.be/dQw4w9WgXcQ?t=1",
            "https://www.youtube.com/embed/dQw4w9WgXcQ",
            "https://www.youtube.com/v/dQw4w9WgXcQ",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "plugin://plugin.video.youtube/play/?video_id=dQw4w9WgXcQ",
        ] {
            assert_eq!(id(url), expected, "{url}");
        }
    }

    #[test]
    fn anything_else_gives_nothing() {
        for url in [
            "",
            "https://vimeo.com/123456",
            "https://www.youtube.com/watch?v=trop-court",
            "https://www.youtube.com/watch?list=abc",
            "https://www.youtube.com/watch?av=dQw4w9WgXcQ",
        ] {
            assert_eq!(id(url), None, "{url}");
        }
        assert_eq!(parse_youtube_id(None), None);
    }
}
