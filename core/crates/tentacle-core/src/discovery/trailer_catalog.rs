//! Le CATALOGUE des bandes-annonces d'un titre (`GET /api/trailers/catalog`,
//! capacité `trailers.catalog`) : sa demande, sa lecture DÉFENSIVE — portage à
//! l'identique de `packages/shared/src/trailers/trailerCatalog.ts`
//! (`trailerCatalogPath`, `readTrailerCatalog`) et des lectures dont il dépend
//! (`previewItemIdOf`, `previewLangOf` de `trailerPreview.ts`).
//!
//! Le serveur rend la liste ORDONNÉE de tout ce qui se joue pour le titre ; le
//! client prend la première entrée qu'il sait lire (`trailer_target`), il ne
//! trie rien lui-même.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// La route, préfixe compris.
pub const TRAILER_CATALOG_ROUTE: &str = "/api/trailers/catalog";

/// Ce que couvre une bande-annonce : le film, la série entière, ou UNE saison.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerScope")]
pub enum TrailerScope {
    Movie,
    Series,
    Season { season: u32 },
}

/// Comment la jouer : un titre de la bibliothèque (lecteur habituel), ou une
/// vidéo en ligne.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerPlayback")]
pub enum TrailerPlayback {
    Jellyfin { item_id: String },
    Youtube { yt_id: String },
    Dailymotion { video_id: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryTrailerEntry")]
pub struct TrailerEntry {
    pub scope: TrailerScope,
    pub playback: TrailerPlayback,
    /// Le libellé de la source, à montrer tel quel.
    pub name: String,
    /// `localized`, `subtitled`, `original` ou `unknown` (par rapport à la langue du serveur).
    pub version: String,
    /// `trailer` ou `teaser`.
    pub r#type: String,
    /// `local`, `allocine`, `tmdb`, `jellyfin` ou `seerr`.
    pub source: String,
}

/// La réponse lue : la liste, la meilleure en tête.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryTrailerCatalog")]
pub struct TrailerCatalog {
    pub entries: Vec<TrailerEntry>,
    /// `false` : une source n'a pas fini, redemander plus tard.
    pub complete: bool,
    /// La langue qui a décidé des versions ; `null` si inconnue.
    pub language: Option<String>,
}

const VERSIONS: &[&str] = &["localized", "subtitled", "original", "unknown"];
const SOURCES: &[&str] = &["local", "allocine", "tmdb", "jellyfin", "seerr"];

fn is_hex(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// L'identifiant Jellyfin d'un titre, sous sa forme courte (32 hexadécimaux,
/// minuscules) ; `None` s'il est illisible (`previewItemIdOf`).
pub fn item_id_of(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    let short = text.len() == 32 && is_hex(text);
    let dashed = {
        let groups: Vec<&str> = text.split('-').collect();
        groups.len() == 5
            && groups.iter().map(|group| group.len()).eq([8, 4, 4, 4, 12])
            && groups.iter().all(|group| is_hex(group))
    };
    (short || dashed).then(|| text.replace('-', "").to_ascii_lowercase())
}

/// La langue retenue : sa langue principale, en minuscules (`fr-CA` → `fr`) ;
/// `None` sans langue lisible (`previewLangOf`).
pub fn lang_of(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    let mut parts = text.split(['-', '_']);
    let primary = parts.next()?;
    let letters = (2..=3).contains(&primary.len()) && primary.bytes().all(|byte| byte.is_ascii_alphabetic());
    let rest = parts.all(|part| (1..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphanumeric()));
    (letters && rest).then(|| primary.to_ascii_lowercase())
}

/// Un numéro de saison lisible (0 à 999), en nombre ou en texte (`catalogSeasonOf`).
pub fn season_of(value: Option<&Value>) -> Option<u32> {
    match value? {
        // `String(nombre)` : seul un entier s'écrit sans point ni exposant.
        Value::Number(number) => {
            let value = number.as_f64()?;
            (value.fract() == 0.0 && (0.0..=999.0).contains(&value)).then_some(value as u32)
        }
        Value::String(text) => {
            let digits = !text.is_empty() && text.len() <= 3 && text.bytes().all(|byte| byte.is_ascii_digit());
            let plain = text == "0" || !text.starts_with('0');
            (digits && plain).then(|| text.parse().ok()).flatten()
        }
        _ => None,
    }
}

/// Le chemin de la demande pour un titre de la bibliothèque
/// (`/api/trailers/catalog?itemId=…[&lang=…]`) ; `None` : demande illisible.
pub fn catalog_path(item_id: Option<&Value>, lang: Option<&Value>) -> Option<String> {
    let item_id = item_id_of(item_id)?;
    let mut path = format!("{TRAILER_CATALOG_ROUTE}?itemId={item_id}");
    if let Some(lang) = lang_of(lang) {
        path.push_str("&lang=");
        path.push_str(&lang);
    }
    Some(path)
}

fn read_scope(value: Option<&Value>) -> Option<TrailerScope> {
    let scope = value?.as_object()?;
    match scope.get("kind").and_then(Value::as_str)? {
        "movie" => Some(TrailerScope::Movie),
        "series" => Some(TrailerScope::Series),
        "season" => season_of(scope.get("season"))
            .filter(|season| *season > 0)
            .map(|season| TrailerScope::Season { season }),
        _ => None,
    }
}

fn read_playback(value: Option<&Value>) -> Option<TrailerPlayback> {
    let playback = value?.as_object()?;
    let text = |name: &str| playback.get(name).and_then(Value::as_str);
    match playback.get("kind").and_then(Value::as_str)? {
        "jellyfin" => item_id_of(playback.get("itemId")).map(|item_id| TrailerPlayback::Jellyfin { item_id }),
        "youtube" => text("ytId")
            .filter(|id| {
                id.len() == 11
                    && id
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
            })
            .map(|id| TrailerPlayback::Youtube { yt_id: id.to_owned() }),
        "dailymotion" => text("videoId")
            .filter(|id| (5..=12).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_alphanumeric()))
            .map(|id| TrailerPlayback::Dailymotion {
                video_id: id.to_owned(),
            }),
        _ => None,
    }
}

fn read_entry(raw: &Value) -> Option<TrailerEntry> {
    let entry = raw.as_object()?;
    let text = |name: &str| entry.get(name).and_then(Value::as_str);
    let scope = read_scope(entry.get("scope"))?;
    let playback = read_playback(entry.get("playback"))?;
    let name = text("name")?;
    let version = text("version").filter(|version| VERSIONS.contains(version))?;
    let source = text("source").filter(|source| SOURCES.contains(source))?;
    let kind = text("type").filter(|kind| matches!(*kind, "trailer" | "teaser"))?;
    Some(TrailerEntry {
        scope,
        playback,
        name: name.to_owned(),
        version: version.to_owned(),
        r#type: kind.to_owned(),
        source: source.to_owned(),
    })
}

/// Lecture DÉFENSIVE d'une réponse 200 : une entrée illisible est écartée (un
/// serveur plus récent peut en apporter d'un genre nouveau), une réponse
/// illisible vaut `None` — le comportement d'avant (`readTrailerCatalog`).
pub fn read_catalog(value: &Value) -> Option<TrailerCatalog> {
    let body = value.as_object()?;
    let entries = body.get("entries")?.as_array()?;
    Some(TrailerCatalog {
        entries: entries.iter().filter_map(read_entry).collect(),
        complete: body.get("complete") != Some(&Value::Bool(false)),
        language: body.get("language").and_then(Value::as_str).map(str::to_owned),
    })
}
