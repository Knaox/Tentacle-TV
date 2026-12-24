//! Les adresses d'Octave (`octavePaths`, `@tentacle-tv/shared/octave/mode`) : `/octave` et ses
//! vues, à la lettre. Encodage et lecture de la requête repris de l'écran Dioxus (`paths.rs`).

pub const HOME: &str = "/octave";
pub const SEARCH: &str = "/octave/search";
pub const LIBRARY: &str = "/octave/library";
pub const LIKED: &str = "/octave/liked";
pub const PLAYLISTS: &str = "/octave/playlists";
pub const SETTINGS: &str = "/octave/settings";
pub const DEVICE: &str = "/octave/device";
/// L'écoute, plein cadre : le titre en cours.
pub const LISTENING: &str = "/octave/listening";

pub fn album(id: &str) -> String {
    format!("/octave/album/{}", encode(id))
}

pub fn artist(id: &str) -> String {
    format!("/octave/artist/{}", encode(id))
}

pub fn home_mix(id: &str) -> String {
    format!("/octave/home-mix/{}", encode(id))
}

pub fn playlist(id: &str) -> String {
    format!("/octave/playlist/{}", encode(id))
}

/// La page d'une playlist de l'extension de musique (`octavePaths.externalPlaylist` : `/octave/mix/<clé>`).
pub fn external_playlist(key: &str) -> String {
    format!("/octave/mix/{}", encode(key))
}

/// La page d'une ambiance de l'extension de musique (`octavePaths.mood`).
pub fn mood(id: &str) -> String {
    format!("/octave/mood/{}", encode(id))
}

/// Une vue d'Octave, d'après son adresse ; une adresse inconnue ramène à l'accueil (`<Navigate to=".">`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum View {
    Home,
    Search,
    Library,
    Liked,
    Playlists,
    Settings,
    Device,
    /// Le titre en cours, en grand, et ce qui le suit.
    Listening,
    Playlist(String),
    Album(String),
    Artist(String),
    HomeMix(String),
    Mood(String),
    /// Une playlist de l'extension (`ExternalPlaylistView`), par sa clé `ext:<extension>:<id>`.
    ExternalPlaylist(String),
    /// Une adresse qui n'a pas de page à elle : l'adresse remplacée (`<Navigate replace />` de CEF).
    Redirect(&'static str),
}

impl View {
    pub fn of(path: &str) -> Self {
        let rest = path.strip_prefix(HOME).unwrap_or("");
        let parts: Vec<String> = rest.split('/').filter(|part| !part.is_empty()).map(decode).collect();
        let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
        match parts.as_slice() {
            ["search"] => Self::Search,
            ["library"] => Self::Library,
            ["liked"] => Self::Liked,
            ["playlists"] => Self::Playlists,
            ["settings"] => Self::Settings,
            ["device"] => Self::Device,
            ["listening"] => Self::Listening,
            ["playlist", id] => Self::Playlist((*id).to_owned()),
            ["album", id] => Self::Album((*id).to_owned()),
            ["artist", id] => Self::Artist((*id).to_owned()),
            ["home-mix", id] => Self::HomeMix((*id).to_owned()),
            ["mood", id] => Self::Mood((*id).to_owned()),
            ["mix", key] => Self::ExternalPlaylist((*key).to_owned()),
            // « Importer » sans partage reçu (`ImportShareEntry`) : les playlists.
            ["import"] => Self::Redirect(PLAYLISTS),
            // Les profils de la Famille vivent dans Réglages d'Octave au bureau.
            ["profiles"] => Self::Redirect(SETTINGS),
            [] => Self::Home,
            // Toute autre adresse : l'accueil (`<Route path="*" element={<Navigate to="." replace />} />`).
            _ => Self::Redirect(HOME),
        }
    }
}

/// Une valeur posée dans une adresse (`encodeURIComponent`).
pub fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// L'inverse de [`encode`] (`decodeURIComponent`, et le « + » d'un formulaire).
fn decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = (bytes[at] == b'%')
            .then(|| value.get(at + 1..at + 3))
            .flatten()
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (bytes[at], hex) {
            (_, Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (b'+', _) => {
                out.push(b' ');
                at += 1;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_adresse_dit_sa_vue() {
        assert_eq!(View::of("/octave"), View::Home);
        assert_eq!(View::of("/octave/album/a%2Fb"), View::Album("a/b".to_owned()));
        // Une adresse sans page à elle se remplace (`<Navigate replace />` de CEF) : REC-40.
        assert_eq!(View::of("/octave/inconnue"), View::Redirect(HOME));
        assert_eq!(View::of("/octave/import"), View::Redirect(PLAYLISTS));
        assert_eq!(View::of("/octave/profiles"), View::Redirect(SETTINGS));
        assert_eq!(View::of("/octave/"), View::Home);
        assert_eq!(View::of(LISTENING), View::Listening);
        assert_eq!(album("a/b"), "/octave/album/a%2Fb");
    }
}
