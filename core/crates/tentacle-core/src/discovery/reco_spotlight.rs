//! « À LA UNE CE SOIR » — la tête de « Pour vous » (`RecoSpotlight` du web) : le titre que le
//! moteur met en avant (`featured` du serveur, sinon la tête de « Pour vous » qui a un visuel
//! large) et ses quatre suivantes (« Ou bien »), dans l'ordre servi — `recoSpotlightOf`
//! (`packages/api-client/src/reco/recoSpotlight.ts`). Chaque titre porte ses adresses : le fond
//! (`recoBackdropUrl`, TMDB `w1280` d'abord), la source du halo et la vignette
//! (`recoAmbilightSourceUrl`, TMDB `w300`), et sa correspondance (`recoMatchOf`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Les alternatives montrées à côté de la une (`RECO_SPOTLIGHT_ALTERNATIVES`).
pub const SPOTLIGHT_ALTERNATIVES: usize = 4;

const TMDB_IMG: &str = "https://image.tmdb.org/t/p";

/// Les adresses Jellyfin d'un FOND (`Backdrop`) : (identifiant, largeur, qualité) → adresse.
pub trait BackdropUrl: Fn(&str, u32, u32) -> String {}
impl<F: Fn(&str, u32, u32) -> String> BackdropUrl for F {}

/// La largeur du fond d'une bannière (`HERO_BACKDROP_WIDTH`).
const BACKDROP_WIDTH: u32 = 1920;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRecoSpotlightItem")]
pub struct RecoSpotlightItem {
    pub key: String,
    pub title: String,
    /// `movie` ou `tv` : « Lire » lance un film, ouvre la fiche d'une série.
    pub media_type: String,
    pub year: Option<f64>,
    /// `null` : hors bibliothèque (le badge « à la demande », la demande par l'extension).
    pub jellyfin_item_id: Option<String>,
    pub vote_average: Option<f64>,
    /// Le fond de la bannière : TMDB `w1280`, sinon le fond de Jellyfin (1920).
    pub backdrop_url: Option<String>,
    /// La source DÉRISOIRE du halo (TMDB `w300`, sinon Jellyfin à 128).
    pub halo_url: Option<String>,
    /// La vignette de « Ou bien » (TMDB `w300`, sinon Jellyfin à 300).
    pub thumb_url: Option<String>,
    /// La correspondance estimée, entier de 0 à 100 ; absente : le moteur ne s'engage pas.
    pub match_percent: Option<f64>,
    /// LA raison, en une phrase (`recoItemReasonText`) ; absente : le moteur ne dit rien.
    #[serde(default)]
    pub reason: Option<super::reco_reason::ReasonText>,
    /// La raison STRUCTURÉE (`why`), préférée à `reason`.
    #[serde(default)]
    pub why: Option<super::reco_why::Phrase>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRecoSpotlight")]
pub struct RecoSpotlight {
    /// La une d'abord, puis ses suivantes — la liste de « Ou bien » (montrée dès deux titres).
    pub choices: Vec<RecoSpotlightItem>,
}

fn text<'a>(item: &'a Value, name: &str) -> Option<&'a str> {
    item.get(name).and_then(Value::as_str).filter(|value| !value.is_empty())
}

/// `hasWideVisual` : un fond TMDB, ou un titre de la bibliothèque.
fn has_wide_visual(item: &Value) -> bool {
    text(item, "backdropPath").is_some() || text(item, "jellyfinItemId").is_some()
}

/// `recoMatchOf` : un entier de 0 à 100, arrondi ; tout le reste ne dit rien.
pub(super) fn match_of(item: &Value) -> Option<f64> {
    let value = item.get("match")?.as_f64()?;
    (value.is_finite() && (0.0..=100.0).contains(&value)).then(|| value.round())
}

fn wide(item: &Value, tmdb: &str, jellyfin: impl FnOnce(&str) -> String) -> Option<String> {
    if let Some(path) = text(item, "backdropPath") {
        return Some(format!("{TMDB_IMG}/{tmdb}{path}"));
    }
    text(item, "jellyfinItemId").map(jellyfin)
}

fn spotlight_item(item: &Value, backdrop: &impl BackdropUrl) -> Option<RecoSpotlightItem> {
    Some(RecoSpotlightItem {
        key: text(item, "key")?.to_owned(),
        title: item.get("title").and_then(Value::as_str).unwrap_or("").to_owned(),
        media_type: text(item, "mediaType").unwrap_or("movie").to_owned(),
        year: item.get("year").and_then(Value::as_f64),
        jellyfin_item_id: text(item, "jellyfinItemId").map(str::to_owned),
        vote_average: item.get("voteAverage").and_then(Value::as_f64),
        backdrop_url: wide(item, "w1280", |id| backdrop(id, BACKDROP_WIDTH, 85)),
        halo_url: wide(item, "w300", |id| backdrop(id, 128, 70)),
        thumb_url: wide(item, "w300", |id| backdrop(id, 300, 80)),
        match_percent: match_of(item),
        reason: super::reco_reason::reco_reason_text(item.get("reasons"), None),
        why: super::reco_why::item_why_phrase(item, None),
    })
}

/// `recoSpotlightOf` : la une d'une page servie, et ses suivantes ; `None` : rien à mettre à la
/// une (pas de « Pour vous », pas de `featured`) — la page pose alors son en-tête compact.
pub fn reco_spotlight(page: &Value, backdrop: impl BackdropUrl) -> Option<RecoSpotlight> {
    let for_you: Vec<&Value> = page
        .get("rows")
        .and_then(Value::as_array)
        .and_then(|rows| {
            rows.iter()
                .find(|row| row.get("key").and_then(Value::as_str) == Some("forYou"))
        })
        .and_then(|row| row.get("items").and_then(Value::as_array))
        .map(|items| items.iter().collect())
        .unwrap_or_default();
    let featured = page
        .get("featured")
        .and_then(|featured| featured.get("item"))
        .filter(|item| item.is_object())
        .or_else(|| for_you.iter().copied().find(|item| has_wide_visual(item)))
        .or_else(|| for_you.first().copied())?;
    let featured_key = text(featured, "key");
    let alternatives = for_you
        .iter()
        .copied()
        .filter(|item| text(item, "key") != featured_key && has_wide_visual(item))
        .take(SPOTLIGHT_ALTERNATIVES);
    let choices: Vec<RecoSpotlightItem> = std::iter::once(featured)
        .chain(alternatives)
        .filter_map(|item| spotlight_item(item, &backdrop))
        .collect();
    (!choices.is_empty()).then_some(RecoSpotlight { choices })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn backdrop(id: &str, width: u32, quality: u32) -> String {
        format!("jf/{id}/Backdrop?maxWidth={width}&quality={quality}")
    }

    fn item(key: &str, backdrop_path: Option<&str>, jellyfin: Option<&str>) -> Value {
        json!({ "key": key, "title": key.to_uppercase(), "backdropPath": backdrop_path, "jellyfinItemId": jellyfin })
    }

    #[test]
    fn the_server_featured_title_leads_then_the_wide_heads_of_for_you() {
        let page = json!({
            "featured": { "item": item("star", Some("/s.jpg"), None) },
            "rows": [{ "key": "forYou", "items": [
                item("a", None, Some("ja")), item("star", Some("/s.jpg"), None), item("bare", None, None),
                item("b", Some("/b.jpg"), None), item("c", None, Some("jc")), item("d", None, Some("jd")),
                item("e", None, Some("je")),
            ] }],
        });
        let spotlight = reco_spotlight(&page, backdrop).unwrap();
        let keys: Vec<&str> = spotlight.choices.iter().map(|choice| choice.key.as_str()).collect();
        assert_eq!(
            keys,
            ["star", "a", "b", "c", "d"],
            "la une, puis quatre suivantes à visuel large"
        );
        let star = &spotlight.choices[0];
        assert_eq!(
            star.backdrop_url.as_deref(),
            Some("https://image.tmdb.org/t/p/w1280/s.jpg")
        );
        assert_eq!(star.halo_url.as_deref(), Some("https://image.tmdb.org/t/p/w300/s.jpg"));
        let a = &spotlight.choices[1];
        assert_eq!(
            a.backdrop_url.as_deref(),
            Some("jf/ja/Backdrop?maxWidth=1920&quality=85")
        );
        assert_eq!(a.thumb_url.as_deref(), Some("jf/ja/Backdrop?maxWidth=300&quality=80"));
    }

    #[test]
    fn without_featured_the_first_wide_head_of_for_you_leads() {
        let page = json!({ "rows": [{ "key": "forYou", "items": [
            item("bare", None, None), item("a", Some("/a.jpg"), None),
        ] }] });
        let keys: Vec<String> = reco_spotlight(&page, backdrop)
            .unwrap()
            .choices
            .into_iter()
            .map(|c| c.key)
            .collect();
        assert_eq!(keys, ["a"]);
    }

    #[test]
    fn nothing_to_feature_without_for_you_nor_featured() {
        let page = json!({ "rows": [{ "key": "trending", "items": [item("a", Some("/a.jpg"), None)] }] });
        assert_eq!(reco_spotlight(&page, backdrop), None);
        assert_eq!(reco_spotlight(&json!({}), backdrop), None);
    }

    #[test]
    fn the_match_is_a_rounded_percentage_or_nothing() {
        let with = |value: Value| match_of(&json!({ "match": value }));
        assert_eq!(with(json!(87.6)), Some(88.0));
        assert_eq!(with(json!(0)), Some(0.0));
        assert_eq!(with(json!(101)), None);
        assert_eq!(with(json!(-1)), None);
        assert_eq!(with(json!("90")), None);
    }
}
