//! CE QUE « LIRE » LANCE d'un titre, et ce que son bouton en dit : lui-même, ou l'épisode à suivre d'une série.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::fiche_words::{Aim, length, play_label};
use super::watch_state::{NextEpisodeResult, format_position};
use crate::jellyfin::models::MediaItem;
use crate::library::search::search_labels::SearchText;
use crate::playback::tracking::{ResumeState, TrackingItem, resume_state};

/// Ce que dit le bouton de lecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TitlePlayVerb {
    Play,
    Resume,
    /// Une série vue en entier : son premier épisode.
    Rewatch,
}

/// Ce que « Lire » lance, et comment le dire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TitlePlay {
    /// Le titre lancé : lui-même, ou l'épisode à suivre d'une série.
    pub item_id: String,
    pub verb: TitlePlayVerb,
    /// « 1:02:03 » : où la lecture reprend.
    pub at: Option<String>,
    /// L'avancement et les minutes restantes ; `null` : rien d'entamé.
    pub resume: Option<ResumeState>,
    /// L'épisode visé, quand c'est une série qu'on lance.
    pub season_number: Option<f64>,
    pub episode_number: Option<f64>,
    /// « Reprendre à 3:18 », « Lire S2 É1 ».
    pub label: SearchText,
    /// « 1 h 05 » : ce qu'il en reste ; `null` : rien d'entamé.
    pub left: Option<String>,
}

impl TitlePlay {
    /// Ce que dit le bouton, une fois sues l'heure de reprise et les saisons de la série. PUR.
    pub(super) fn said(mut self, seasons: Option<f64>) -> Self {
        let aim = Aim {
            verb: self.verb,
            at: self.at.as_deref(),
            season: self.season_number,
            episode: self.episode_number,
        };
        self.label = play_label(&aim, seasons);
        self.left = length(self.resume.as_ref().and_then(|resume| resume.remaining_minutes));
        self
    }
}

fn resume_of(item: &Value) -> Option<ResumeState> {
    resume_state(&serde_json::from_value::<TrackingItem>(item.clone()).ok()?)
}

pub(super) fn marked(play: TitlePlay, id: &str, seasons: Option<f64>) -> TitlePlay {
    if play.item_id != id {
        return play;
    }
    TitlePlay {
        verb: TitlePlayVerb::Play,
        at: None,
        resume: None,
        ..play
    }
    .said(seasons)
}

/// La lecture d'un titre qui se lit lui-même.
pub(super) fn play_itself(item: &Value) -> Option<TitlePlay> {
    let resume = resume_of(item);
    let ticks = item
        .pointer("/UserData/PlaybackPositionTicks")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    Some(
        TitlePlay {
            item_id: item.get("Id")?.as_str()?.to_owned(),
            verb: if resume.is_some() {
                TitlePlayVerb::Resume
            } else {
                TitlePlayVerb::Play
            },
            at: resume.is_some().then(|| format_position(ticks as i64)),
            resume,
            season_number: None,
            episode_number: None,
            label: SearchText::default(),
            left: None,
        }
        .said(None),
    )
}

/// La lecture d'une série : son épisode à suivre.
pub fn play_series(next: &NextEpisodeResult) -> Option<TitlePlay> {
    let (episode, verb): (&MediaItem, _) = match next {
        NextEpisodeResult::Continue { episode, .. } => (episode, TitlePlayVerb::Resume),
        NextEpisodeResult::Start { episode } | NextEpisodeResult::Next { episode } => (episode, TitlePlayVerb::Play),
        NextEpisodeResult::Completed { first } => (first.as_deref()?, TitlePlayVerb::Rewatch),
    };
    let own = (verb == TitlePlayVerb::Resume)
        .then(|| serde_json::to_value(episode).ok().as_ref().and_then(play_itself))
        .flatten();
    Some(
        TitlePlay {
            item_id: episode.id.clone(),
            verb,
            at: own.as_ref().and_then(|play| play.at.clone()),
            resume: own.and_then(|play| play.resume),
            season_number: episode.parent_index_number.map(f64::from),
            episode_number: episode.index_number.map(f64::from),
            label: SearchText::default(),
            left: None,
        }
        .said(None),
    )
}
