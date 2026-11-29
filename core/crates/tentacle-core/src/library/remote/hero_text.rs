//! Ce que la BANNIÈRE de l'accueil écrit sur un titre — `HeroContent.tsx`,
//! `HeroEyebrow.tsx` et `HeroMetaLine.tsx` de l'ancien web : le sur-titre
//! (« Continuer », le code d'un épisode, « Lire »), le nom montré, la ligne
//! d'informations (année, classement, note, durée, trois genres), l'avancement
//! et ce que « Lire » ouvre. La vue n'a plus qu'à poser les mots.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::hero_quality::{HeroChip, HeroLanguages, hero_quality};
use crate::jellyfin::models::MediaItem;
use crate::library::detail::watch_state::format_episode_code_dot;

/// Un libellé : une clé i18n, ou un texte tel quel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HeroLabel {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub text: Option<String>,
}

/// Ce que « Lire » ouvre : le lecteur sur ce titre, ou la fiche (une série :
/// l'épisode à lire se choisit sur sa fiche).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "id", rename_all = "camelCase")]
#[ts(export)]
pub enum HeroPlay {
    Watch(String),
    Detail(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HeroText {
    pub eyebrow: HeroLabel,
    /// La série d'un épisode, sinon le titre.
    pub display_name: String,
    pub year: Option<i32>,
    pub official_rating: Option<String>,
    pub community_rating: Option<f64>,
    /// « 1h 32min », « 45min » (`formatDuration`).
    pub runtime: Option<String>,
    /// Trois genres au plus.
    pub genres: Vec<String>,
    /// L'avancement, seulement entre 0 et 100 exclus (« Reprendre » au lieu de « Lire »).
    pub progress_percent: Option<f64>,
    /// Le code d'un épisode (« S1 · E2 », `formatEpisodeCode` par défaut), en suffixe de « Lire ».
    pub episode_code: Option<String>,
    pub play: HeroPlay,
    /// La fiche que « Plus d'infos » ouvre (la série d'un épisode).
    pub detail_id: String,
    /// Les puces de qualité (« 4K », « Vision », « Atmos ») et la pastille des langues (`hero_quality`).
    /// `default` : le dernier contenu connu d'une version d'avant se relit encore.
    #[serde(default)]
    pub quality: Vec<HeroChip>,
    #[serde(default)]
    pub languages: Option<HeroLanguages>,
}

const TICKS_PER_SECOND: i64 = 10_000_000;

/// `formatDuration` : rien sous une seconde ni au-delà de 30 jours (donnée fausse).
pub fn format_duration(ticks: Option<i64>) -> Option<String> {
    let ticks = ticks.filter(|ticks| *ticks > 0)?;
    let seconds = ticks / TICKS_PER_SECOND;
    if seconds > 30 * 86_400 {
        return None;
    }
    let (hours, minutes) = (seconds / 3600, (seconds % 3600) / 60);
    Some(match hours {
        0 => format!("{minutes}min"),
        _ => format!("{hours}h {minutes:02}min"),
    })
}

pub fn hero_text(item: &MediaItem) -> HeroText {
    let episode = item.r#type == "Episode";
    let display_name = match (episode, &item.series_name) {
        (true, Some(series)) => series.clone(),
        _ => item.name.clone(),
    };
    let progress = item
        .user_data
        .as_ref()
        .and_then(|data| data.played_percentage)
        .unwrap_or(0.0);
    let progress_percent = (progress > 0.0 && progress < 100.0).then_some(progress);
    let key = |key: &str| HeroLabel {
        key: Some(key.to_owned()),
        text: None,
    };
    let episode_code = episode.then(|| format_episode_code_dot(item.parent_index_number, item.index_number));
    let eyebrow = match (progress_percent, &episode_code) {
        (Some(_), _) => key("common:continueLabel"),
        (None, Some(code)) => HeroLabel {
            key: None,
            text: Some(code.clone()),
        },
        (None, None) => key("common:play"),
    };
    let (quality, languages) = hero_quality(item);
    let detail_id = match (episode, &item.series_id) {
        (true, Some(series)) => series.clone(),
        _ => item.id.clone(),
    };
    HeroText {
        eyebrow,
        display_name,
        year: item.production_year,
        official_rating: item.official_rating.clone().filter(|rating| !rating.is_empty()),
        community_rating: item.community_rating,
        runtime: format_duration(item.run_time_ticks),
        genres: item.genres.iter().flatten().take(3).cloned().collect(),
        progress_percent,
        episode_code,
        play: match item.r#type.as_str() {
            "Series" => HeroPlay::Detail(item.id.clone()),
            _ => HeroPlay::Watch(item.id.clone()),
        },
        detail_id,
        quality,
        languages,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(value: serde_json::Value) -> MediaItem {
        serde_json::from_value(value).expect("titre")
    }

    #[test]
    fn durations_are_written_like_the_old_web() {
        assert_eq!(format_duration(Some(600_000_000)), Some("1min".to_owned()));
        assert_eq!(format_duration(Some(55_200_000_000)), Some("1h 32min".to_owned()));
        assert_eq!(format_duration(Some(0)), None);
        assert_eq!(format_duration(Some(31 * 86_400 * TICKS_PER_SECOND)), None);
    }

    #[test]
    fn a_started_movie_says_continue_and_plays_itself() {
        let text = hero_text(&item(
            json!({ "Id": "m", "Name": "Charge", "Type": "Movie", "ProductionYear": 2022,
            "CommunityRating": 7.1, "RunTimeTicks": 600_000_000i64, "Genres": ["Animation", "Action", "Drame", "SF"],
            "UserData": { "PlayedPercentage": 33.0 } }),
        ));
        assert_eq!(text.eyebrow.key.as_deref(), Some("common:continueLabel"));
        assert_eq!(text.genres, ["Animation", "Action", "Drame"]);
        assert_eq!(
            (text.progress_percent, text.runtime.as_deref()),
            (Some(33.0), Some("1min"))
        );
        assert_eq!(text.play, HeroPlay::Watch("m".to_owned()));
    }

    #[test]
    fn an_episode_shows_its_code_and_its_series() {
        let text = hero_text(&item(
            json!({ "Id": "e", "Name": "Pilote", "Type": "Episode", "SeriesName": "Dark",
            "SeriesId": "s", "ParentIndexNumber": 1, "IndexNumber": 2 }),
        ));
        assert_eq!(text.eyebrow.text.as_deref(), Some("S1 · E2"));
        assert_eq!((text.display_name.as_str(), text.detail_id.as_str()), ("Dark", "s"));
        let series = hero_text(&item(json!({ "Id": "s", "Name": "Dark", "Type": "Series" })));
        assert_eq!(
            (series.eyebrow.key.as_deref(), series.play),
            (Some("common:play"), HeroPlay::Detail("s".to_owned()))
        );
    }
}
