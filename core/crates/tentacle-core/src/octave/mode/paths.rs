//! Les ADRESSES du mode et ses ONGLETS — `octave/mode/octavePaths.ts` et
//! `octaveTabs.ts`. Les adresses traversent le stockage (page gardée) et les
//! liens profonds : elles ne se renomment jamais.

pub const OCTAVE_BASE_PATH: &str = "/octave";

/// Les pages sans identifiant, par leur nom (`octavePaths.<nom>`).
pub const OCTAVE_FIXED_PAGES: [(&str, &str); 10] = [
    ("home", "/octave"),
    ("search", "/octave/search"),
    ("library", "/octave/library"),
    ("liked", "/octave/liked"),
    ("playlists", "/octave/playlists"),
    ("import", "/octave/import"),
    ("device", "/octave/device"),
    ("settings", "/octave/settings"),
    ("profiles", "/octave/profiles"),
    ("account", "/octave/account"),
];

/// Les pages à identifiant : leur nom (`octavePaths.<nom>(id)`) et leur segment.
pub const OCTAVE_ENTITY_PAGES: [(&str, &str); 6] = [
    ("playlist", "playlist"),
    ("externalPlaylist", "mix"),
    ("mood", "mood"),
    ("homeMix", "home-mix"),
    ("album", "album"),
    ("artist", "artist"),
];

/// `encodeURIComponent` : tout sauf `A-Z a-z 0-9 - _ . ! ~ * ' ( )`.
pub fn encode_uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// L'adresse d'une page d'Octave ; `None` : un nom de page inconnu, ou un
/// identifiant qui manque.
pub fn octave_path(page: &str, id: Option<&str>) -> Option<String> {
    if let Some((_, path)) = OCTAVE_FIXED_PAGES.iter().find(|(name, _)| *name == page) {
        return Some((*path).to_owned());
    }
    let (_, segment) = OCTAVE_ENTITY_PAGES.iter().find(|(name, _)| *name == page)?;
    Some(format!("{OCTAVE_BASE_PATH}/{segment}/{}", encode_uri_component(id?)))
}

/// Le lien d'un album/artiste : Jellyfin d'abord, sinon la clé externe.
pub fn entity_target(jellyfin_id: Option<&str>, external: Option<(&str, &str)>) -> Option<String> {
    if let Some(id) = jellyfin_id.filter(|id| !id.is_empty()) {
        return Some(id.to_owned());
    }
    external.map(|(plugin_id, id)| format!("ext:{plugin_id}:{id}"))
}

pub const OCTAVE_TABS: [&str; 4] = ["home", "search", "library", "offline"];

/// La racine d'un onglet (« Hors ligne » : « Sur cet appareil »).
pub fn octave_tab_root(tab: &str) -> Option<&'static str> {
    match tab {
        "home" => Some("/octave"),
        "search" => Some("/octave/search"),
        "library" => Some("/octave/library"),
        "offline" => Some("/octave/device"),
        _ => None,
    }
}

/// Le chemin sans sa question ni sa barre finale.
fn bare(path: &str) -> &str {
    let cut = path.split(['?', '#']).next().unwrap_or("");
    if cut.len() > 1 {
        cut.strip_suffix('/').unwrap_or(cut)
    } else {
        cut
    }
}

/// L'onglet allumé sur `path` ; `previous` pour une page empilée sans onglet à elle.
pub fn octave_tab_of<'a>(path: &str, previous: &'a str) -> &'a str {
    let bare_path = bare(path);
    if bare_path == OCTAVE_BASE_PATH {
        return "home";
    }
    let Some(rest) = bare_path
        .strip_prefix(OCTAVE_BASE_PATH)
        .and_then(|rest| rest.strip_prefix('/'))
    else {
        return previous;
    };
    match rest.split('/').next().unwrap_or("") {
        "search" => "search",
        "device" => "offline",
        "library" | "liked" | "playlists" | "playlist" => "library",
        _ => previous,
    }
}

/// `path` est-il la RACINE d'un onglet (pas une page empilée dessus) ?
pub fn is_octave_tab_root(path: &str) -> bool {
    let bare_path = bare(path);
    OCTAVE_TABS.iter().any(|tab| octave_tab_root(tab) == Some(bare_path))
}
