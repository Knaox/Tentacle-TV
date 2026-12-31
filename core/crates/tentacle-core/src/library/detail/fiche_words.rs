//! LES MOTS D'UN TITRE, prêts à écrire : ce que dit son bouton de lecture, sa ligne de précisions, ses « Informations ». Des clés
//! à traduire et des durées déjà écrites ; le client n'y choisit rien, il traduit et met en page. PUR.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::title_play::TitlePlayVerb;
use super::title_sheet::TitleSheetView;
use super::view::FicheView;
use crate::library::js_num::js_round;
use crate::library::search::search_labels::SearchText;
use crate::text::measure::{DurationStyle, duration_text};

/// « 48 min », « 2 h », « 1 h 05 » : les mêmes dans toutes les langues de l'app.
pub fn length(minutes: Option<f64>) -> Option<String> {
    let minutes = minutes.filter(|minutes| *minutes > 0.0)?;
    duration_text(minutes * 60_000.0, "fr", DurationStyle::Length)
}

fn count(value: f64) -> String {
    format!("{value:.0}")
}

/// Ce qu'un bouton de lecture lance : l'épisode visé, et l'heure où il reprend.
pub(super) struct Aim<'a> {
    pub verb: TitlePlayVerb,
    pub at: Option<&'a str>,
    pub season: Option<f64>,
    pub episode: Option<f64>,
}

/// « Reprendre à 3:18 », « Reprendre l'épisode 3 », « Lire S2 É1 » : la saison ne se dit que s'il y en a plusieurs.
pub(super) fn play_label(aim: &Aim<'_>, seasons: Option<f64>) -> SearchText {
    let resume = match aim.verb {
        TitlePlayVerb::Rewatch => return SearchText::key("titleMobile:rewatch", &[]),
        verb => verb == TitlePlayVerb::Resume,
    };
    if let Some(episode) = aim.episode {
        let season = aim.season.filter(|_| seasons.unwrap_or(1.0) > 1.0);
        let key = match (season.is_some(), resume) {
            (true, true) => "titleMobile:resumeSeason",
            (true, false) => "titleMobile:playSeason",
            (false, true) => "titleMobile:resumeEpisode",
            (false, false) => "titleMobile:playEpisode",
        };
        let place = [("season", count(season.unwrap_or(1.0))), ("episode", count(episode))];
        return SearchText::key(key, &place);
    }
    match aim.at.filter(|_| resume) {
        Some(at) => SearchText::key("titleMobile:resumeAt", &[("time", at.to_owned())]),
        None => SearchText::key("titleMobile:play", &[]),
    }
}

fn seasons_or_length(seasons: Option<f64>, minutes: Option<f64>) -> Option<SearchText> {
    match seasons.filter(|seasons| *seasons > 0.0) {
        Some(seasons) => Some(SearchText::key("titleMobile:seasons", &[("count", count(seasons))])),
        None => length(minutes).map(SearchText::text),
    }
}

/// Sous le nom, dans la feuille : « 2012, 12 min, Science-fiction », ou l'épisode dans sa série.
pub(super) fn sheet_note(view: &TitleSheetView) -> Vec<SearchText> {
    if let ("Episode", Some(series), Some(episode)) = (view.kind.as_str(), &view.series_name, view.episode_number) {
        let place = [
            ("series", series.clone()),
            ("season", count(view.season_number.unwrap_or(1.0))),
            ("episode", count(episode)),
        ];
        return vec![SearchText::key("titleMobile:episodeOf", &place)];
    }
    let minutes = view.runtime_minutes.filter(|_| view.kind != "Series");
    [
        view.year.map(|year| SearchText::text(count(year))),
        seasons_or_length(view.season_count, minutes),
        view.genres.first().map(SearchText::text),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// « 2012 », « 2008 à 2013 », « Depuis 2019 ».
fn years(view: &FicheView) -> Option<SearchText> {
    let from = view.year?;
    let start = ("from", count(from));
    Some(match view.end_year.filter(|_| view.kind == "Series") {
        Some(end) if end != from => SearchText::key("titleMobile:yearsUntil", &[start, ("to", count(end))]),
        None if view.kind == "Series" && view.status.as_deref() == Some("Continuing") => {
            SearchText::key("titleMobile:yearsSince", &[start])
        }
        _ => SearchText::text(count(from)),
    })
}

/// Ce que dure ce titre à lui seul ; une série, une collection n'ont pas de durée à elles.
pub(super) fn own_minutes(view: &FicheView) -> Option<f64> {
    view.runtime_minutes
        .filter(|_| !matches!(view.kind.as_str(), "Series" | "BoxSet"))
}

/// Sous le nom, dans la scène de la fiche : la place d'un épisode, l'année, la durée ou les saisons, deux genres.
pub(super) fn headline(view: &FicheView) -> Vec<SearchText> {
    let genres: Vec<&str> = view.genres.iter().take(2).map(String::as_str).collect();
    [
        view.episode_code.as_ref().map(SearchText::text),
        years(view),
        seasons_or_length(view.season_count, own_minutes(view)),
        (!genres.is_empty()).then(|| SearchText::text(genres.join(", "))),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Une ligne d'« Informations ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FactKey {
    OriginalTitle,
    Released,
    Runtime,
    Certificate,
    Critics,
    Studios,
    Picture,
    Audio,
    Subtitles,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FactLine {
    pub key: FactKey,
    pub value: SearchText,
    /// Sous elle : le détail des pistes.
    pub note: Option<String>,
    /// La durée : ce qu'il reste à voir, en minutes. L'heure de fin se compte du moment où la fiche s'ouvre.
    pub left: Option<f64>,
}

/// Les langues des pistes ont leur ligne ; ceci en est le détail : « English, Dolby Digital Plus, 5.1 ».
fn tracks(view: &FicheView) -> Option<String> {
    let mut labels: Vec<&str> = Vec::new();
    for track in view.facts.tech.iter().flat_map(|tech| &tech.audio) {
        if labels.len() < 6 && !labels.contains(&track.label.as_str()) {
            labels.push(&track.label);
        }
    }
    (!labels.is_empty()).then(|| labels.join(" · "))
}

/// L'image du fichier : « H264 1920×1080, HDR10 », sinon ce que la scène en dit.
fn picture(view: &FicheView) -> String {
    let parts: Vec<&str> = match view
        .facts
        .tech
        .as_ref()
        .and_then(|tech| Some((tech.video.as_ref()?, tech)))
    {
        Some((video, tech)) => [Some(video.as_str()), tech.range.as_deref()]
            .into_iter()
            .flatten()
            .collect(),
        None => view.meta.chips.iter().map(|chip| chip.text.as_str()).collect(),
    };
    parts.join(", ")
}

/// INFORMATIONS : une ligne sans valeur n'y est pas.
pub(super) fn facts(view: &FicheView) -> Vec<FactLine> {
    let tracks = tracks(view);
    let languages = view.facts.audio.join(", ");
    let studios: Vec<&str> = view.studios.iter().take(4).map(String::as_str).collect();
    let critics = view.critic_rating.filter(|score| *score > 0.0);
    let line = |key: FactKey, value: Option<SearchText>| {
        let value =
            value.filter(|value| value.key.is_some() || value.text.as_ref().is_some_and(|text| !text.is_empty()))?;
        Some(FactLine {
            key,
            value,
            note: None,
            left: None,
        })
    };
    let text = |text: String| Some(SearchText::text(text));
    let minutes = own_minutes(view);
    let left = view
        .resume
        .as_ref()
        .and_then(|resume| resume.remaining_minutes)
        .or(minutes);
    let own_title = view.original_title.clone().filter(|_| view.kind != "Episode");
    let audio = if languages.is_empty() {
        tracks.clone().unwrap_or_default()
    } else {
        languages.clone()
    };
    [
        line(FactKey::OriginalTitle, own_title.and_then(text)),
        line(FactKey::Released, view.facts.released.clone().and_then(text)),
        line(FactKey::Runtime, length(minutes).and_then(text)).map(|line| FactLine { left, ..line }),
        line(FactKey::Certificate, view.official_rating.clone().and_then(text)),
        line(
            FactKey::Critics,
            critics.map(|score| SearchText::key("titleMobile:criticsValue", &[("score", count(js_round(score)))])),
        ),
        line(FactKey::Studios, text(studios.join(", "))),
        line(FactKey::Picture, text(picture(view))),
        line(FactKey::Audio, text(audio)).map(|line| FactLine {
            note: tracks.filter(|_| !languages.is_empty()),
            ..line
        }),
        line(FactKey::Subtitles, text(view.facts.subtitles.join(", "))),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[cfg(test)]
#[path = "fiche_words_tests.rs"]
mod tests;
