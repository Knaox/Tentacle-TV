//! Le « profil de spectateur » — portage de `viewingStats/badges.ts` : trois
//! traits au plus, chacun gagné sur les chiffres de la période et accompagné du
//! chiffre qui le justifie. Jamais sur trop peu de données (deux heures), et
//! toujours sur la DURÉE, jamais sur un compte d'épisodes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::rhythm::RhythmInsight;

pub const BADGES_MIN_SECONDS: f64 = 2.0 * 3600.0;
pub const BADGES_MAX: usize = 3;
pub const BINGER_SECONDS: f64 = 3.0 * 3600.0;
const DIVERSITY_SHARE: f64 = 0.1;

/// Ce que les traits lisent de `/api/stats/me` — le reste de la réponse passe tel quel.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BadgeInput {
    pub totals: Totals,
    pub split: Split,
    pub records: Records,
    pub top_series: Vec<Named>,
    pub genres: Vec<Share>,
    pub decades: Vec<Decade>,
    pub listening: Listening,
    pub origins: Origins,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Totals {
    pub seconds: f64,
    pub movies: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Split {
    pub movie_seconds: f64,
    pub series_seconds: f64,
    pub anime_seconds: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Records {
    pub binge: Option<Binge>,
    pub longest_streak: Option<Streak>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Binge {
    pub series_name: String,
    pub seconds: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Streak {
    pub days: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Named {
    pub name: String,
    pub seconds: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Share {
    pub share: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Decade {
    pub decade: f64,
    pub seconds: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Listening {
    pub languages: Vec<Share>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Origins {
    pub countries: Vec<Share>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "StatsViewerBadge")]
pub struct ViewerBadge {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    pub strength: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub share: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub count: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub seconds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label: Option<String>,
}

fn badge(key: &'static str, strength: f64) -> ViewerBadge {
    ViewerBadge {
        key,
        strength,
        share: None,
        count: None,
        seconds: None,
        label: None,
    }
}

pub fn viewer_badges(stats: &BadgeInput, max: usize, rhythm: &RhythmInsight) -> Vec<ViewerBadge> {
    let total = stats.totals.seconds;
    if total < BADGES_MIN_SECONDS {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut add = |badge: ViewerBadge| {
        if badge.strength >= 1.0 {
            out.push(badge);
        }
    };
    let shared = |key, strength, share| ViewerBadge {
        share: Some(share),
        ..badge(key, strength)
    };
    if rhythm.total_seconds >= BADGES_MIN_SECONDS {
        add(shared("nightOwl", rhythm.late_share / 0.35, rhythm.late_share));
        add(shared("earlyBird", rhythm.early_share / 0.25, rhythm.early_share));
        add(shared("weekend", rhythm.weekend_share / 0.5, rhythm.weekend_share));
    }
    if let Some(binge) = stats.records.binge.as_ref().filter(|binge| binge.seconds > 0.0) {
        add(ViewerBadge {
            seconds: Some(binge.seconds),
            label: Some(binge.series_name.clone()),
            ..badge("binger", binge.seconds / BINGER_SECONDS)
        });
    }
    if let Some(streak) = &stats.records.longest_streak {
        add(ViewerBadge {
            count: Some(streak.days),
            ..badge("regular", streak.days / 7.0)
        });
    }
    let split = &stats.split;
    if stats.totals.movies >= 3.0 {
        add(shared(
            "cinephile",
            split.movie_seconds / total / 0.6,
            split.movie_seconds / total,
        ));
    }
    add(shared(
        "seriesAddict",
        split.series_seconds / total / 0.7,
        split.series_seconds / total,
    ));
    add(shared(
        "animeFan",
        split.anime_seconds / total / 0.35,
        split.anime_seconds / total,
    ));
    if let Some(top) = stats.top_series.first().filter(|_| total >= 5.0 * 3600.0) {
        add(ViewerBadge {
            label: Some(top.name.clone()),
            ..shared("loyal", top.seconds / total / 0.4, top.seconds / total)
        });
    }
    if stats.genres.len() >= 6 && stats.genres[0].share < 0.4 {
        add(ViewerBadge {
            count: Some(stats.genres.len() as f64),
            ..badge("explorer", 1.0 + (0.4 - stats.genres[0].share))
        });
    }
    // Le plus regardé des décennies d'avant 2000 (tri STABLE, comme `sort` : à égalité, le premier).
    let mut old: Vec<&Decade> = stats.decades.iter().filter(|decade| decade.decade < 2000.0).collect();
    old.sort_by(|a, b| b.seconds.total_cmp(&a.seconds));
    if let Some(oldest) = old.first() {
        add(ViewerBadge {
            label: Some(super::number_text(oldest.decade)),
            ..shared("vintage", oldest.seconds / total / 0.3, oldest.seconds / total)
        });
    }
    let heard = stats
        .listening
        .languages
        .iter()
        .filter(|language| language.share >= DIVERSITY_SHARE)
        .count() as f64;
    add(ViewerBadge {
        count: Some(heard),
        ..badge("polyglot", heard / 3.0)
    });
    let countries = stats
        .origins
        .countries
        .iter()
        .filter(|country| country.share >= DIVERSITY_SHARE)
        .count() as f64;
    add(ViewerBadge {
        count: Some(countries),
        ..badge("worldly", countries / 4.0)
    });
    out.sort_by(|a, b| b.strength.total_cmp(&a.strength));
    out.truncate(max);
    out
}
