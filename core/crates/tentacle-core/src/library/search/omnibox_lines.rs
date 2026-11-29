//! LA PALETTE PRÊTE À DESSINER (N1) — ce que chaque option de l'omnibox ÉCRIT (`search_labels`) :
//! son titre, sa méta, sa raison, son image, sa progression, où elle mène (`optionPath` de
//! `omniboxModel.ts`) ; pour la palette entière, la complétion en ligne du meilleur résultat, les
//! nombres de chaque section et le temps de la recherche.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::omnibox::{OmniboxOption, OmniboxSection, OmniboxTarget};
use super::search_labels::{
    SearchText, initials, inline_completion, item_meta, match_reason, number, person_meta, text_at,
};
use crate::extensions::text::ExtBadge;
use crate::playback::tracking::{EpisodeCodeStyle, format_episode_code};
use crate::text::encode_uri_component;

/// La forme de l'image d'une ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OmniboxImage {
    /// Une affiche 2:3 (titre).
    Poster,
    /// Une vignette 16:9 (épisode, reprise).
    Wide,
    /// Une photo ronde (personne).
    Round,
    /// Pas d'image (récente, genre, « tous les résultats »).
    None,
}

/// Ce qu'une option écrit, et où elle mène.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OmniboxLine {
    pub title: String,
    /// Les morceaux de la méta, joints par « · ».
    pub meta: Vec<SearchText>,
    /// Après « — » (le nombre de titres d'une personne qui a des rôles).
    pub meta_tail: Option<SearchText>,
    /// Pourquoi ce titre (« Avec … », « Studio : … ») ; à l'accent.
    pub reason: Option<SearchText>,
    pub image_url: Option<String>,
    pub image: OmniboxImage,
    /// Les initiales d'une personne sans photo.
    pub initials: Option<String>,
    /// La progression (0 à 100) ; `played` : vu.
    pub progress: Option<f64>,
    pub played: bool,
    /// Le nombre d'une puce (genre, studio).
    pub count: Option<f64>,
    /// L'adresse ouverte ; `None` : une recherche récente (elle remplit le champ).
    pub path: Option<String>,
    /// « Lire » / « Reprendre » du meilleur résultat (un film) : l'identifiant à lire.
    pub play_id: Option<String>,
    /// La pastille d'un titre hors bibliothèque (« Demandé »), dans les mots de l'extension.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub badge: Option<ExtBadge>,
}

/// La palette entière : les options du moteur, leur ligne, la complétion, les nombres.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OmniboxPalette {
    pub query: String,
    pub options: Vec<OmniboxOption>,
    pub lines: Vec<OmniboxLine>,
    /// La suite du meilleur résultat, déjà tapé exclu (`inlineCompletion`).
    pub completion: Option<String>,
    /// Les nombres de films, séries, collections, personnes (`totals`).
    pub totals: [Option<f64>; 4],
    pub took_ms: Option<f64>,
    /// Les termes pliés de la saisie : de quoi surligner les mots trouvés (`HighlightedText`).
    #[serde(default)]
    pub terms: Vec<String>,
}

pub(super) fn base_line(title: String, image: OmniboxImage) -> OmniboxLine {
    OmniboxLine {
        title,
        meta: Vec::new(),
        meta_tail: None,
        reason: None,
        image_url: None,
        image,
        initials: None,
        progress: None,
        played: false,
        count: None,
        path: None,
        play_id: None,
        badge: None,
    }
}

fn with_watch(mut line: OmniboxLine, item: &Value) -> OmniboxLine {
    line.played = item.pointer("/UserData/Played").and_then(Value::as_bool) == Some(true);
    line.progress = number(item, "/UserData/PlayedPercentage").filter(|percent| *percent > 0.0);
    line.image_url = text_at(item, "/imageUrl");
    line
}

/// La ligne d'une option (`OmniboxRows`, `OmniboxTopHit`, `OmniboxChips`, `optionPath`).
pub fn line_of(option: &OmniboxOption, locale: &str) -> OmniboxLine {
    match &option.target {
        OmniboxTarget::Item { hit } => {
            let item = hit.get("item").cloned().unwrap_or(Value::Null);
            let id = text_at(&item, "/Id").unwrap_or_default();
            let mut line = with_watch(
                base_line(text_at(&item, "/Name").unwrap_or_default(), OmniboxImage::Poster),
                &item,
            );
            line.meta = item_meta(&item, locale);
            line.reason = match_reason(hit);
            line.path = Some(format!("/media/{id}"));
            let movie = text_at(&item, "/Type").as_deref() == Some("Movie");
            line.play_id = (option.section == OmniboxSection::Top && movie).then_some(id);
            line
        }
        OmniboxTarget::Person { person } => {
            let (id, name) = (
                text_at(person, "/id").unwrap_or_default(),
                text_at(person, "/name").unwrap_or_default(),
            );
            let mut line = base_line(name.clone(), OmniboxImage::Round);
            (line.meta, line.meta_tail) = person_meta(person);
            line.image_url = text_at(person, "/imageUrl");
            line.initials = Some(initials(&name));
            line.path = Some(format!(
                "/search?person={}&name={}",
                encode_uri_component(&id),
                encode_uri_component(&name)
            ));
            line
        }
        OmniboxTarget::Episode { item } => {
            let mut line = with_watch(
                base_line(text_at(item, "/Name").unwrap_or_default(), OmniboxImage::Wide),
                item,
            );
            let series = text_at(item, "/SeriesName").unwrap_or_default();
            let (season, episode) = (number(item, "/ParentIndexNumber"), number(item, "/IndexNumber"));
            let code = (season.is_some() && episode.is_some())
                .then(|| format_episode_code(season, episode, EpisodeCodeStyle::Dot));
            line.meta = vec![SearchText::text(match code {
                Some(code) => format!("{series} · {code}"),
                None => series,
            })];
            line.path = text_at(item, "/Id").map(|id| format!("/media/{id}"));
            line
        }
        OmniboxTarget::Resume { item } => {
            let episode = text_at(item, "/Type").as_deref() == Some("Episode");
            let series = text_at(item, "/SeriesName").filter(|_| episode);
            let name = text_at(item, "/Name").unwrap_or_default();
            let mut line = with_watch(
                base_line(series.unwrap_or_else(|| name.clone()), OmniboxImage::Wide),
                item,
            );
            line.meta = if episode {
                vec![SearchText::text(name)]
            } else {
                item_meta(item, locale)
            };
            line.path = text_at(item, "/Id").map(|id| format!("/media/{id}"));
            line
        }
        OmniboxTarget::Facet { kind, facet } => {
            let name = text_at(facet, "/name").unwrap_or_default();
            // `displayFacet` : la première lettre en capitale.
            let mut chars = name.chars();
            let shown = chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect())
                .unwrap_or_default();
            let mut line = base_line(shown, OmniboxImage::None);
            line.count = number(facet, "/count");
            line.meta = vec![SearchText::key(format!("search:{kind}"), &[])];
            line.path = Some(format!("/search?{kind}={}", encode_uri_component(&name)));
            line
        }
        OmniboxTarget::Seasons { .. } | OmniboxTarget::External { .. } => {
            super::omnibox_beyond::beyond_line(&option.target)
                .unwrap_or_else(|| base_line(String::new(), OmniboxImage::None))
        }
        OmniboxTarget::Recent { query } => base_line(query.clone(), OmniboxImage::None),
        OmniboxTarget::All { query } => {
            let mut line = base_line(String::new(), OmniboxImage::None);
            line.meta = vec![SearchText::key("search:allResults", &[("query", query.clone())])];
            line.path = Some(format!("/search?q={}", encode_uri_component(query)));
            line
        }
    }
}

/// La palette d'une saisie : les lignes, et la complétion du meilleur résultat.
pub fn palette_of(query: &str, options: Vec<OmniboxOption>, page: Option<&Value>, locale: &str) -> OmniboxPalette {
    let lines = options.iter().map(|option| line_of(option, locale)).collect();
    let top = page.and_then(|page| page.get("top")).filter(|top| !top.is_null());
    let top_name = top.and_then(|top| match top.get("kind").and_then(Value::as_str) {
        Some("item") => text_at(top, "/hit/item/Name"),
        Some("person") => text_at(top, "/hit/name"),
        _ => None,
    });
    let totals = ["movies", "series", "collections", "people"].map(|kind| {
        page.and_then(|page| page.pointer(&format!("/totals/{kind}")))
            .and_then(Value::as_f64)
    });
    OmniboxPalette {
        query: query.to_owned(),
        completion: top_name.and_then(|name| inline_completion(query, &name)),
        totals,
        took_ms: page.and_then(|page| number(page, "/tookMs")),
        // Les termes du moteur du serveur (`terms`), sinon ceux de la saisie, pliés.
        terms: page
            .and_then(|page| page.get("terms"))
            .and_then(Value::as_array)
            .map(|terms| terms.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            .unwrap_or_else(|| super::highlight::query_terms(query)),
        options,
        lines,
    }
}

/// La page de recherche (`searchView`) et ce qu'elle ÉCRIT : son meilleur résultat
/// (`TopResultHero`) et ses puces de genres et de studios (`FacetChips`), par les règles de la
/// palette.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SearchPageLines {
    #[ts(type = "unknown")]
    pub page: Value,
    pub top: Option<OmniboxLine>,
    /// Le décor du meilleur résultat (`backdropUrl`, son décor À LUI).
    pub top_backdrop: Option<String>,
    pub top_is_person: bool,
    pub facets: Vec<OmniboxLine>,
}

pub fn page_lines(page: Value, locale: &str) -> SearchPageLines {
    let options = super::omnibox::result_options(Some(&page), &[], "", Vec::new());
    let pick = |section: OmniboxSection| options.iter().filter(move |option| option.section == section);
    let top = pick(OmniboxSection::Top).next();
    SearchPageLines {
        top: top.map(|option| line_of(option, locale)),
        top_backdrop: text_at(&page, "/top/hit/item/backdropUrl"),
        top_is_person: top.is_some_and(|option| matches!(option.target, OmniboxTarget::Person { .. })),
        facets: pick(OmniboxSection::Facets)
            .map(|option| line_of(option, locale))
            .collect(),
        page,
    }
}

#[cfg(test)]
#[path = "omnibox_lines_tests.rs"]
mod tests;
