//! Les MOTS d'une arrivée dans la bibliothèque — titre et corps de l'annonce,
//! dans la langue du compte. Pendant de
//! `apps/backend/src/services/libraryAddedFormat.ts`, à l'identique : en
//! direct, la notification locale dit exactement ce que dit aujourd'hui la
//! notification poussée par le serveur.
//!
//! Français : « <média> est sorti·e sur Tentacle TV », avec accord (film et
//! épisode au masculin, saison au féminin). Plusieurs épisodes d'une même
//! saison → « Série — Saison N (X épisodes) » ; un épisode isolé reste
//! « Série S01E02 — Titre ». Seuls les films et les épisodes s'annoncent.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

const PREVIEW_MAX: usize = 3;

/// Un titre de la bibliothèque, réduit à ce qu'une annonce en lit (noms de l'API de Jellyfin).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export, rename = "DiscoveryLibItem")]
pub struct LibItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub r#type: String,
    #[serde(default)]
    #[ts(optional)]
    pub series_name: Option<String>,
    /// La série parente d'un épisode.
    #[serde(default)]
    #[ts(optional)]
    pub series_id: Option<String>,
    /// Le numéro de saison d'un épisode.
    #[serde(default)]
    #[ts(optional)]
    pub parent_index_number: Option<i64>,
    #[serde(default)]
    #[ts(optional)]
    pub index_number: Option<i64>,
    #[serde(default)]
    #[ts(optional)]
    pub provider_ids: Option<BTreeMap<String, String>>,
}

/// La langue d'une annonce : celle de l'interface du compte, français par défaut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "DiscoveryPushLang")]
pub enum PushLang {
    #[default]
    Fr,
    En,
}

/// `raw?.trim().toLowerCase().startsWith("en") ? "en" : "fr"`.
pub fn normalize_push_lang(raw: Option<&str>) -> PushLang {
    let english = raw.is_some_and(|raw| crate::text::js_trim(raw).to_lowercase().starts_with("en"));
    if english { PushLang::En } else { PushLang::Fr }
}

/// Le titre et le corps d'une annonce.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryAnnouncementText")]
pub struct AnnouncementText {
    pub title: String,
    pub body: String,
}

struct Label {
    text: String,
    feminine: bool,
}

/// Suffixe « est sorti·e / sont sorti·e·s sur Tentacle TV » selon genre et nombre.
pub fn released_suffix(feminine: bool, plural: bool) -> String {
    let verb = match (plural, feminine) {
        (true, true) => "sont sorties",
        (true, false) => "sont sortis",
        (false, true) => "est sortie",
        (false, false) => "est sorti",
    };
    format!("{verb} sur Tentacle TV")
}

fn series_of(item: &LibItem) -> &str {
    item.series_name.as_deref().unwrap_or(&item.name)
}

/// Libellé d'un épisode isolé : « Série S01E02 — Titre ».
fn describe_episode(item: &LibItem) -> Label {
    let series = series_of(item);
    let code = match (item.parent_index_number, item.index_number) {
        (Some(season), Some(episode)) => format!(" S{season:02}E{episode:02}"),
        _ => String::new(),
    };
    let own = if !item.name.is_empty() && item.name != series {
        format!(" — {}", item.name)
    } else {
        String::new()
    };
    Label {
        text: format!("{series}{code}{own}"),
        feminine: false,
    }
}

/// Libellé d'une saison : « Série — Saison N (X épisodes) ».
fn season_label(series: &str, season: Option<i64>, episodes: usize, lang: PushLang) -> Label {
    let word = if lang == PushLang::En { "Season" } else { "Saison" };
    let base = season.map_or_else(|| series.to_owned(), |season| format!("{series} — {word} {season}"));
    let unit = if lang == PushLang::En { "episodes" } else { "épisodes" };
    let count = if episodes >= 2 {
        format!(" ({episodes} {unit})")
    } else {
        String::new()
    };
    Label {
        text: format!("{base}{count}"),
        feminine: true,
    }
}

/// Les titres arrivés en libellés : films tels quels, épisodes regroupés par saison.
fn build_labels(items: &[LibItem], lang: PushLang) -> Vec<Label> {
    // Une saison : sa série, son numéro, ses épisodes — dans l'ordre où elles paraissent.
    let mut groups: Vec<(&str, Option<i64>, Vec<&LibItem>)> = Vec::new();
    let mut labels: Vec<Label> = Vec::new();
    for item in items {
        if item.r#type == "Movie" {
            labels.push(Label {
                text: item.name.clone(),
                feminine: false,
            });
        } else if item.r#type == "Episode" {
            let (series, season) = (series_of(item), item.parent_index_number);
            match groups
                .iter_mut()
                .find(|(name, number, _)| *name == series && *number == season)
            {
                Some((_, _, episodes)) => episodes.push(item),
                None => groups.push((series, season, vec![item])),
            }
        }
    }
    for (series, season, episodes) in &groups {
        labels.push(match episodes.as_slice() {
            [only] => describe_episode(only),
            _ => season_label(series, *season, episodes.len(), lang),
        });
    }
    let mut seen: Vec<String> = Vec::new();
    labels.retain(|label| {
        let fresh = !label.text.is_empty() && !seen.contains(&label.text);
        if fresh {
            seen.push(label.text.clone());
        }
        fresh
    });
    labels
}

fn preview(labels: &[Label]) -> String {
    let texts: Vec<&str> = labels
        .iter()
        .take(PREVIEW_MAX)
        .map(|label| label.text.as_str())
        .collect();
    let extra = if labels.len() > PREVIEW_MAX {
        format!(" +{}", labels.len() - PREVIEW_MAX)
    } else {
        String::new()
    };
    format!("{}{extra}", texts.join(" · "))
}

/// Annonce d'arrivée pour un abonné aux nouveautés.
pub fn compose_items(items: &[LibItem], lang: PushLang) -> AnnouncementText {
    let labels = build_labels(items, lang);
    if let [only] = labels.as_slice() {
        let body = if lang == PushLang::En {
            "Now on Tentacle TV".to_owned()
        } else {
            released_suffix(only.feminine, false)
        };
        return AnnouncementText {
            title: only.text.clone(),
            body,
        };
    }
    let title = if lang == PushLang::En {
        format!("{} new additions on Tentacle TV", labels.len())
    } else {
        format!("{} nouveautés sur Tentacle TV", labels.len())
    };
    AnnouncementText {
        title,
        body: preview(&labels),
    }
}

/// Annonce d'arrivée pour celui qui l'a demandée.
pub fn compose_requested(items: &[LibItem], lang: PushLang) -> AnnouncementText {
    let labels = build_labels(items, lang);
    let english = lang == PushLang::En;
    if let [only] = labels.as_slice() {
        let body = if english {
            "Your request is now on Tentacle TV"
        } else {
            "Votre demande est disponible sur Tentacle TV"
        };
        return AnnouncementText {
            title: only.text.clone(),
            body: body.to_owned(),
        };
    }
    let title = if english {
        "Your requests are now available"
    } else {
        "Vos demandes sont disponibles"
    };
    AnnouncementText {
        title: title.to_owned(),
        body: preview(&labels),
    }
}

/// La fiche à ouvrir au tap : le film quand l'annonce n'en porte qu'un, la
/// série quand elle ne parle que d'elle. Plusieurs contenus : pas de cible.
pub fn push_target(items: &[LibItem]) -> Option<String> {
    let mut movies: Vec<&str> = Vec::new();
    let mut series: Vec<&str> = Vec::new();
    for item in items {
        let parent = item.series_id.as_deref().filter(|id| !id.is_empty());
        match (item.r#type.as_str(), parent) {
            ("Movie", _) if !movies.contains(&item.id.as_str()) => movies.push(&item.id),
            ("Episode", Some(parent)) if !series.contains(&parent) => series.push(parent),
            // Un épisode sans série : rien de sûr à ouvrir.
            ("Episode", None) => return None,
            _ => {}
        }
    }
    match (movies.as_slice(), series.as_slice()) {
        ([movie], []) => Some((*movie).to_owned()),
        ([], [show]) => Some((*show).to_owned()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_of_an_announcement_is_english_or_french() {
        assert_eq!(normalize_push_lang(Some(" EN-us ")), PushLang::En);
        assert_eq!(normalize_push_lang(Some("english")), PushLang::En);
        assert_eq!(normalize_push_lang(Some("fr")), PushLang::Fr);
        assert_eq!(normalize_push_lang(Some("de")), PushLang::Fr);
        assert_eq!(normalize_push_lang(None), PushLang::Fr);
    }
}
