//! Ce qu'une extension sait dire et faire d'un titre HORS bibliothèque — le
//! contrat `titles` (`packages/shared/src/search/pluginTitles.ts`), à
//! l'identique : la clé d'un titre (« movie:603 », « tv:1399 »), la SOURCE
//! (le premier plugin actif et configuré qui déclare `titles`), et les
//! adresses de ses routes.
//!
//! Le cœur ne sait RIEN de ce que « demander » veut dire chez l'extension : il
//! valide la forme, rend ses mots, relaie le geste. Aucun nom d'extension ici.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::text::{field, js_truthy, plugin_route, plugin_url, safe_path};

/// Au plus autant de titres par question à l'extension (longueur d'URL).
pub const TITLE_STATE_BATCH: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtTitleMediaType")]
pub enum TitleMediaType {
    Movie,
    Tv,
}

impl TitleMediaType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Tv => "tv",
        }
    }
}

/// Une clé lue : son type et son identifiant TMDB.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtParsedTitleKey")]
pub struct ParsedTitleKey {
    pub media_type: TitleMediaType,
    pub tmdb_id: i64,
}

/// La source des titres, telle que le manifeste de l'extension la déclare.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtTitleProvider")]
pub struct TitleProvider {
    pub plugin_id: String,
    pub state_path: String,
    /// `null` : l'extension dit où en sont les titres, sans offrir de les demander.
    pub request_path: Option<String>,
    /// Le droit du compte ; `null` : l'extension ne le déclare pas.
    pub access_path: Option<String>,
    /// Les titres que le compte attend.
    pub mine_path: Option<String>,
    /// Les saisons d'une série, à choisir sur place.
    pub seasons_path: Option<String>,
    /// Les saisons qui manquent à des séries de la bibliothèque.
    pub gaps_path: Option<String>,
}

pub fn title_key(media_type: TitleMediaType, tmdb_id: i64) -> String {
    format!("{}:{tmdb_id}", media_type.as_str())
}

/// « series » (vocabulaire de la recherche) et « tv » (celui de TMDB) désignent la même chose.
pub fn title_media_type(kind: &str) -> TitleMediaType {
    if kind == "movie" {
        TitleMediaType::Movie
    } else {
        TitleMediaType::Tv
    }
}

/// `^[1-9]\d{0,9}$` : un identifiant TMDB écrit en clair.
pub fn tmdb_id_text(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    let ok = (1..=10).contains(&bytes.len()) && bytes[0] != b'0' && bytes.iter().all(u8::is_ascii_digit);
    if ok { text.parse().ok() } else { None }
}

/// `^(movie|tv):([1-9]\d{0,9})$`.
pub fn parse_title_key(key: &str) -> Option<ParsedTitleKey> {
    let (kind, id) = key.split_once(':')?;
    let media_type = match kind {
        "movie" => TitleMediaType::Movie,
        "tv" => TitleMediaType::Tv,
        _ => return None,
    };
    Some(ParsedTitleKey {
        media_type,
        tmdb_id: tmdb_id_text(id)?,
    })
}

/// `plugin.configEnabled === true ? plugin.<contrat> : undefined`, s'il est « vrai ».
pub fn declared<'a>(plugin: &'a Value, contract: &str) -> Option<&'a Value> {
    let enabled = field(plugin, "configEnabled").and_then(Value::as_bool) == Some(true);
    field(plugin, contract).filter(|declared| enabled && js_truthy(Some(declared)))
}

/// L'identifiant d'un plugin de la liste active. Le serveur ne relaie que des
/// textes : toute autre valeur écarte le plugin.
pub fn plugin_id(plugin: &Value) -> Option<&str> {
    field(plugin, "pluginId")?.as_str()
}

/// La source des titres : le premier plugin actif, configuré, qui la déclare.
pub fn title_provider(plugins: &[Value]) -> Option<TitleProvider> {
    plugins.iter().find_map(|plugin| {
        let titles = declared(plugin, "titles")?;
        let state_path = safe_path(field(titles, "state"))?;
        let optional = |name: &str| safe_path(field(titles, name)).map(str::to_owned);
        Some(TitleProvider {
            plugin_id: plugin_id(plugin)?.to_owned(),
            state_path: state_path.to_owned(),
            request_path: optional("request"),
            access_path: optional("access"),
            mine_path: optional("mine"),
            seasons_path: optional("seasons"),
            gaps_path: optional("gaps"),
        })
    })
}

pub fn title_state_url(provider: &TitleProvider, keys: &[String], lang: &str) -> String {
    plugin_url(
        &provider.plugin_id,
        &provider.state_path,
        &[("keys", &keys.join(",")), ("lang", lang)],
    )
}

pub fn title_request_url(provider: &TitleProvider) -> Option<String> {
    provider
        .request_path
        .as_deref()
        .map(|path| plugin_route(&provider.plugin_id, path))
}

pub fn titles_access_url(provider: &TitleProvider) -> Option<String> {
    provider
        .access_path
        .as_deref()
        .map(|path| plugin_route(&provider.plugin_id, path))
}

/// Les titres attendus ; `origin` : ceux de cette origine seulement — sinon tous.
pub fn my_titles_url(provider: &TitleProvider, lang: &str, origin: Option<&str>) -> Option<String> {
    let path = provider.mine_path.as_deref()?;
    let mut pairs = vec![("lang", lang)];
    if let Some(origin) = origin.filter(|origin| !origin.is_empty()) {
        pairs.push(("origin", origin));
    }
    Some(plugin_url(&provider.plugin_id, path, &pairs))
}

/// Une série seulement : un film ne se demande pas par saisons.
pub fn title_seasons_url(provider: &TitleProvider, key: &str, lang: &str) -> Option<String> {
    let path = provider.seasons_path.as_deref()?;
    let series = parse_title_key(key).is_some_and(|parsed| parsed.media_type == TitleMediaType::Tv);
    series.then(|| plugin_url(&provider.plugin_id, path, &[("key", key), ("lang", lang)]))
}

/// `null` : l'extension ne déclare pas la route, ou aucune série parmi les clés.
pub fn title_gaps_url(provider: &TitleProvider, keys: &[String], lang: &str) -> Option<String> {
    let series: Vec<&str> = keys
        .iter()
        .map(String::as_str)
        .filter(|key| parse_title_key(key).is_some_and(|parsed| parsed.media_type == TitleMediaType::Tv))
        .collect();
    let path = provider.gaps_path.as_deref()?;
    (!series.is_empty()).then(|| {
        plugin_url(
            &provider.plugin_id,
            path,
            &[("keys", &series.join(",")), ("lang", lang)],
        )
    })
}

/// La clé TMDB d'une SÉRIE de la bibliothèque (son `ProviderIds.Tmdb`), ou rien.
pub fn series_title_key(item: &Value) -> Option<String> {
    if field(item, "Type")?.as_str()? != "Series" {
        return None;
    }
    let ids = field(item, "ProviderIds")?;
    let raw = [field(ids, "Tmdb"), field(ids, "tmdb")]
        .into_iter()
        .flatten()
        .find(|value| !value.is_null())?;
    Some(title_key(TitleMediaType::Tv, tmdb_id_text(raw.as_str()?)?))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_key_is_a_type_and_a_plain_tmdb_id() {
        assert_eq!(
            parse_title_key("movie:603"),
            Some(ParsedTitleKey {
                media_type: TitleMediaType::Movie,
                tmdb_id: 603
            })
        );
        assert_eq!(
            parse_title_key("tv:9999999999").map(|parsed| parsed.tmdb_id),
            Some(9_999_999_999)
        );
        for bad in [
            "series:1",
            "movie:0",
            "movie:01",
            "movie:",
            "movie:12345678901",
            "tv:1:2",
            "tv:1 ",
            "tv:١",
            "MOVIE:1",
        ] {
            assert_eq!(parse_title_key(bad), None, "{bad}");
        }
        assert_eq!(title_key(title_media_type("series"), 1399), "tv:1399");
    }

    #[test]
    fn a_library_series_gives_its_key() {
        assert_eq!(
            series_title_key(&json!({ "Type": "Series", "ProviderIds": { "Tmdb": "1399" } })).as_deref(),
            Some("tv:1399")
        );
        assert_eq!(
            series_title_key(&json!({ "Type": "Series", "ProviderIds": { "Tmdb": null, "tmdb": "7" } })).as_deref(),
            Some("tv:7")
        );
        assert_eq!(
            series_title_key(&json!({ "Type": "Movie", "ProviderIds": { "Tmdb": "603" } })),
            None
        );
        assert_eq!(
            series_title_key(&json!({ "Type": "Series", "ProviderIds": { "Tmdb": 1399 } })),
            None
        );
        assert_eq!(series_title_key(&json!({ "Type": "Series" })), None);
    }
}
