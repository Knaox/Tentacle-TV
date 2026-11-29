//! Le manifeste `music` d'une extension, VALIDÉ (`readPluginMusicManifest`),
//! et le fournisseur trouvé dans la liste des extensions actives
//! (`findMusicProvider`). Règles pures.

use serde_json::{Map, Value, json};

use crate::octave::js;
use crate::octave::mode::paths::encode_uri_component;

/// Les routes facultatives du contrat, dans l'ordre du TypeScript.
const PATH_KEYS: [&str; 19] = [
    "prefetch",
    "like",
    "playlistAdd",
    "pending",
    "played",
    "album",
    "artist",
    "suggest",
    "playlist",
    "radio",
    "typingPause",
    "rights",
    "offline",
    "moods",
    "mood",
    "importRead",
    "importTracks",
    "releases",
    "playability",
];

/// Un chemin de route sûr : `/` puis 1 à 100 lettres, chiffres, `_`, `-`, `/`, sans `//`.
fn safe_path(value: Option<&Value>) -> Option<&str> {
    let path = value?.as_str()?;
    let rest = path.strip_prefix('/')?;
    let safe = (1..=100).contains(&rest.len())
        && rest
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'/'));
    (safe && !path.contains("//")).then_some(path)
}

/// Les valeurs de `allowed` que la liste `raw` contient, dans l'ordre d'`allowed`.
fn listed(raw: Option<&Value>, allowed: &[&str]) -> Vec<Value> {
    let Some(Value::Array(given)) = raw else {
        return Vec::new();
    };
    allowed
        .iter()
        .filter(|name| given.iter().any(|value| value.as_str() == Some(**name)))
        .map(|name| json!(name))
        .collect()
}

/// Le contrat `music` d'un manifeste, validé ; `None` s'il est absent ou sans
/// `search` ET `resolve` valides.
pub fn read_plugin_music_manifest(raw: Option<&Value>) -> Option<Map<String, Value>> {
    let m = raw?.as_object()?;
    let mut out = Map::new();
    out.insert("search".to_owned(), json!(safe_path(m.get("search"))?));
    out.insert("resolve".to_owned(), json!(safe_path(m.get("resolve"))?));
    for key in PATH_KEYS {
        if let Some(path) = safe_path(m.get(key)) {
            out.insert(key.to_owned(), json!(path));
        }
    }
    if m.get("prefetchAlbums") == Some(&Value::Bool(true)) && out.contains_key("prefetch") {
        out.insert("prefetchAlbums".to_owned(), json!(true));
    }
    if m.get("importBatches") == Some(&Value::Bool(true)) && out.contains_key("importTracks") {
        out.insert("importBatches".to_owned(), json!(true));
    }
    let kinds = listed(m.get("searchKinds"), &["tracks", "albums", "artists", "playlists"]);
    if !kinds.is_empty() {
        out.insert("searchKinds".to_owned(), Value::Array(kinds));
    }
    let sources = listed(m.get("importSources"), &["spotify", "apple", "deezer", "youtube"]);
    if !sources.is_empty() {
        // Celles que l'extension lit EN ENTIER, parmi celles qu'elle sait lire (jamais YouTube).
        let own: Vec<&str> = sources
            .iter()
            .filter_map(Value::as_str)
            .filter(|k| *k != "youtube")
            .collect();
        let first = listed(m.get("importReadFirst"), &own);
        out.insert("importSources".to_owned(), Value::Array(sources));
        if !first.is_empty() {
            out.insert("importReadFirst".to_owned(), Value::Array(first));
        }
    }
    let releases = listed(m.get("releaseSources"), &["bandcamp", "files"]);
    if !releases.is_empty() {
        out.insert("releaseSources".to_owned(), Value::Array(releases));
    }
    // Un nom de section par langue (deux lettres), 60 caractères au plus.
    match m.get("labels") {
        Some(Value::Object(given)) => {
            let labels: Map<String, Value> = given
                .iter()
                .filter(|(lang, text)| {
                    lang.len() == 2
                        && lang.bytes().all(|byte| byte.is_ascii_lowercase())
                        && text.as_str().is_some_and(|text| js::utf16_len(text) <= 60)
                })
                .map(|(lang, text)| (lang.clone(), text.clone()))
                .collect();
            out.insert("labels".to_owned(), Value::Object(labels));
        }
        // Une liste est un objet pour JavaScript : aucune de ses clés n'est une langue.
        Some(Value::Array(_)) => {
            out.insert("labels".to_owned(), json!({}));
        }
        _ => {}
    }
    Some(out)
}

/// L'extension qui rend la musique hors bibliothèque.
#[derive(Clone, Debug, PartialEq)]
pub struct MusicProvider {
    pub plugin_id: String,
    pub name: Value,
    pub music: Map<String, Value>,
}

impl MusicProvider {
    /// Le chemin (sur le serveur Tentacle) d'une route que l'extension déclare.
    pub fn route(&self, key: &str) -> Option<String> {
        let path = self.music.get(key)?.as_str()?;
        Some(format!("/api/plugins/{}{path}", encode_uri_component(&self.plugin_id)))
    }

    /// Ce titre (album, artiste) vient-il de CETTE extension ?
    pub fn owns(&self, plugin_id: Option<&str>) -> bool {
        plugin_id.is_some_and(|id| !id.is_empty() && id == self.plugin_id)
    }

    pub fn to_json(&self) -> Value {
        json!({ "pluginId": self.plugin_id, "name": self.name, "music": self.music })
    }
}

/// La première extension active, CONFIGURÉE, qui déclare un contrat `music` valide.
pub fn find_music_provider(plugins: Option<&Value>) -> Option<MusicProvider> {
    plugins?.as_array()?.iter().find_map(|plugin| {
        if plugin.get("configEnabled") != Some(&Value::Bool(true)) {
            return None;
        }
        let music = read_plugin_music_manifest(plugin.get("music"))?;
        Some(MusicProvider {
            plugin_id: plugin.get("pluginId")?.as_str()?.to_owned(),
            name: plugin.get("name").cloned().unwrap_or(Value::Null),
            music,
        })
    })
}

/// Le nom de la section de recherche dans la langue de l'interface, sinon celui de repli.
pub fn music_section_label(provider: &MusicProvider, lang: &str, fallback: &str) -> String {
    let labels = provider.music.get("labels").and_then(Value::as_object);
    let short = js::utf16_prefix(lang, 2);
    labels
        .and_then(|labels| labels.get(short).or_else(|| labels.get("en")))
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .to_owned()
}
