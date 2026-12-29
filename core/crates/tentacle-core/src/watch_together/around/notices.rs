//! Ce que fait le groupe, en une phrase : trois au plus par-dessus le film, chacune trois secondes et demie, jamais deux fois la
//! même en même temps.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::affinity::store::Toast;
use super::super::room_state::WtToastEffect;
use super::strip::{kind_words, say};
use crate::text::said::Said;

const STAYS_MS: u32 = 3_500;
const MAX: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtNoticeTone")]
pub enum NoticeTone {
    Success,
    Error,
    Info,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtRoomNotice")]
pub struct RoomNotice {
    pub id: u32,
    pub tone: NoticeTone,
    pub text: Said,
    pub stays_ms: u32,
}

pub(super) struct News {
    tone: NoticeTone,
    text: Said,
}

fn tone_of(name: &str) -> NoticeTone {
    match name {
        "success" => NoticeTone::Success,
        "error" => NoticeTone::Error,
        _ => NoticeTone::Info,
    }
}

impl News {
    pub fn of_room(toast: &WtToastEffect) -> Self {
        let params = toast.params.iter().flatten();
        Self {
            tone: tone_of(toast.kind),
            text: params.fold(say(toast.key), |said, (name, value)| said.with(name, value.as_str())),
        }
    }

    pub fn of_affinity(toast: &Toast) -> Self {
        let words = &toast.said;
        let mut text = say(&words.key);
        for (name, value) in [("name", &words.name), ("title", &words.title)] {
            if let Some(value) = value {
                text = text.with(name, value.as_str());
            }
        }
        if let Some(kind) = words.kind {
            text = text.with("kind", kind_words(kind));
        }
        Self {
            tone: tone_of(&toast.tone),
            text,
        }
    }
}

#[derive(Default)]
pub(super) struct Notices {
    pub shown: Vec<RoomNotice>,
    last: u32,
}

impl Notices {
    /// Un avis de plus ; `over_the_film` : il s'y range. `None` : il y est déjà.
    pub fn make(&mut self, news: News, over_the_film: bool) -> Option<RoomNotice> {
        if over_the_film && self.shown.iter().any(|notice| notice.text == news.text) {
            return None;
        }
        self.last += 1;
        let notice = RoomNotice {
            id: self.last,
            tone: news.tone,
            text: news.text,
            stays_ms: STAYS_MS,
        };
        if over_the_film {
            self.shown.push(notice.clone());
            let extra = self.shown.len().saturating_sub(MAX);
            self.shown.drain(..extra);
        }
        Some(notice)
    }

    pub fn drop(&mut self, id: u32) {
        self.shown.retain(|notice| notice.id != id);
    }
}
