//! LES PHRASES d'un titre en route ou gardé : laquelle dire, et ce qui s'y écrit. Le texte reste aux traductions de l'app ;
//! le choix se fait ici, une fois, pour le téléphone et pour l'ordinateur. PUR.
//!
//! ⚠️ Chacun a ses clés : celles de l'ordinateur parlent de « téléchargement », un mot qu'aucun écran du téléphone
//! n'écrit (`offline:`, `packages/shared/src/i18n/locales/fr/offline.ts`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::outlook::Mood;
use super::queue::{OfflineQueueRow, OfflineRowState};
use super::ready::OfflineReadyRow;
use crate::offline::engine::rows::OfflineVariant;
use crate::offline::rules::catalog::KeptLine;
use crate::offline::rules::connectivity::OfflineTransferWait;
use crate::text::measure::{DurationStyle, duration_text};

/// Pour qui on parle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Un téléphone, une tablette.
    Handheld,
    Computer,
}

/// Une phrase : sa clé de traduction, et ce qui s'y écrit (`count` choisit le pluriel).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflinePhrase {
    pub key: String,
    pub params: BTreeMap<String, OfflinePhraseValue>,
}

/// Une valeur d'une phrase, ou un morceau d'une ligne : un nombre, un texte déjà écrit, une autre phrase.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum OfflinePhraseValue {
    Number(i64),
    Text(String),
    Phrase(OfflinePhrase),
}

pub(crate) fn phrase(key: &str) -> OfflinePhrase {
    OfflinePhrase {
        key: key.to_owned(),
        params: BTreeMap::new(),
    }
}

impl OfflinePhrase {
    fn with(mut self, name: &str, value: OfflinePhraseValue) -> Self {
        self.params.insert(name.to_owned(), value);
        self
    }

    pub(crate) fn number(self, name: &str, value: i64) -> Self {
        self.with(name, OfflinePhraseValue::Number(value))
    }

    pub(crate) fn text(self, name: &str, value: String) -> Self {
        self.with(name, OfflinePhraseValue::Text(value))
    }
}

/// Pourquoi un titre n'est pas arrivé. Les codes du moteur sont stables ; un inconnu ne se montre jamais tel quel.
pub fn failure(code: Option<&str>, place: Place) -> OfflinePhrase {
    phrase(match code {
        Some("disk-full") => "downloads:errorDiskFull",
        Some("integrity") => "downloads:errorIntegrity",
        Some("unavailable") => "downloads:errorUnavailable",
        Some("io") => "downloads:errorIo",
        Some("audio") => "downloads:errorAudio",
        Some("missing") => "downloads:errorMissing",
        Some("finalize") if place == Place::Handheld => "offline:errorFinalize",
        Some("finalize") => "downloads:errorFinalize",
        _ => "downloads:errorUnexpected",
    })
}

/// Où en est un titre de la file. `again` : une relance est prévue (l'ordinateur le dit dans la phrase, le téléphone
/// compte les secondes à côté).
pub fn state(
    state: OfflineRowState,
    percent: Option<i64>,
    error_code: Option<&str>,
    again: bool,
    place: Place,
) -> OfflinePhrase {
    use OfflineRowState as S;
    use Place::{Computer, Handheld};
    match (state, place) {
        (S::Failed, Computer) if again => {
            let reason = failure(error_code, place);
            phrase("mueDownloads:rowAgain").with("reason", OfflinePhraseValue::Phrase(reason))
        }
        (S::Failed, _) => failure(error_code, place),
        (S::Running, Handheld) => match percent {
            Some(percent) => phrase("offline:rowRunning").number("percent", percent),
            None => phrase("offline:rowRunningUnknown"),
        },
        (S::Running, Computer) => phrase("mueDownloads:running"),
        (S::Preparing, Handheld) => phrase("offline:statusPreparing"),
        (S::Preparing, Computer) => phrase("downloads:statusPreparing"),
        (S::Finalizing, Handheld) => phrase("offline:statusFinalizing"),
        (S::Finalizing, Computer) => phrase("downloads:statusFinalizing"),
        (S::Queued, Handheld) => phrase("offline:rowQueued"),
        (S::Queued, Computer) => phrase("downloads:statusQueued"),
        (S::Paused, Handheld) => phrase("offline:rowPaused"),
        (S::Paused, Computer) => phrase("downloads:statusPaused"),
        (S::WaitsForWifi, _) => phrase("offline:stateWaitingWifi"),
        (S::WaitsForNetwork, Handheld) => phrase("offline:stateWaitingNetwork"),
        (S::WaitsForNetwork, Computer) => phrase("mueDownloads:rowCut"),
    }
}

/// « 9 min », « 1 h 05 », « moins d'une minute » : ce qui reste, en minutes.
pub fn time_text(minutes: i64, lang: &str) -> String {
    let style = if minutes < 1 {
        DurationStyle::Wait
    } else {
        DurationStyle::LengthPadded
    };
    #[allow(clippy::cast_precision_loss)]
    duration_text(minutes.max(0) as f64 * 60_000.0, lang, style).unwrap_or_default()
}

/// Ce qui reste à voir d'un titre entamé : « encore 1 h 05 ».
pub fn left_to_watch(minutes: i64, lang: &str) -> OfflinePhrase {
    phrase("offline:minutesToGo").text("time", time_text(minutes, lang))
}

/// La ligne sous un titre en route : « 3 sur 8 arrivés », « En cours, 64 % », « Encore 6 min ».
pub fn queue_note(row: &OfflineQueueRow, lang: &str) -> Vec<OfflinePhrase> {
    let landed = row.series.then(|| {
        phrase("offline:rowLanded")
            .number("landed", row.landed)
            .number("count", row.count)
    });
    let now = state(
        row.state,
        row.percent,
        row.error_code.as_deref(),
        false,
        Place::Handheld,
    );
    let left = row.minutes_left.filter(|_| row.state == OfflineRowState::Running);
    let left = left.map(|minutes| phrase("offline:rowLeft").text("time", time_text(minutes, lang)));
    landed.into_iter().chain([now]).chain(left).collect()
}

/// À droite du grand nombre : ce que la file attend, sinon ce qu'elle fait.
pub fn mood(
    mood: Mood,
    waits: Option<OfflineTransferWait>,
    minutes_left: Option<i64>,
    failed: i64,
    lang: &str,
) -> OfflinePhrase {
    match (waits, mood, minutes_left) {
        (Some(OfflineTransferWait::Wifi), ..) => phrase("offline:queueWaitingWifi"),
        (Some(OfflineTransferWait::Network), ..) | (None, Mood::Cut, _) => phrase("offline:queueWaitingNetwork"),
        (None, Mood::Running, Some(minutes)) => phrase("offline:queueLeft").text("time", time_text(minutes, lang)),
        (None, Mood::Running, None) => phrase("offline:queueEstimating"),
        (None, Mood::Preparing, _) => phrase("offline:queuePreparing"),
        (None, Mood::Waiting, _) => phrase("offline:queueWaiting"),
        (None, Mood::NoRoom, _) => phrase("offline:queueNoRoom"),
        (None, Mood::Paused, _) => phrase("offline:queuePaused"),
        (None, Mood::Failed, _) => phrase("offline:queueFailed").number("count", failed),
    }
}

/// « Qualité d'origine », « Allégé 720p » ; `variant` nul : une série en mêle plusieurs. `pmax` : l'ancienne qualité
/// d'origine en MP4, encore sur des téléphones.
pub fn version(variant: Option<OfflineVariant>, preset: Option<&str>) -> OfflinePhrase {
    match (variant, preset) {
        (None, _) => phrase("offline:versionMixed"),
        (Some(_), Some("pmax")) => phrase("offline:variantRemux"),
        (Some(OfflineVariant::Light), Some(preset)) => {
            let height = preset.strip_prefix('p').unwrap_or(preset);
            phrase("offline:versionLight").text("height", height.to_owned())
        }
        _ => phrase("offline:sheetOriginal"),
    }
}

/// La ligne sous un titre prêt : « Qualité d'origine », « 4,8 Go », « Vu ».
pub fn ready_note(row: &OfflineReadyRow) -> Vec<OfflinePhraseValue> {
    let what = if row.series_key.is_none() {
        version(row.variant, row.preset.as_deref())
    } else {
        phrase("offline:rowEpisodes").number("count", row.episodes)
    };
    let watched = row
        .watched
        .then(|| OfflinePhraseValue::Phrase(phrase("offline:watched")));
    [
        OfflinePhraseValue::Phrase(what),
        OfflinePhraseValue::Text(row.size_text.clone()),
    ]
    .into_iter()
    .chain(watched)
    .collect()
}

/// Le nom d'une ligne, dans les mots du téléphone : la règle est celle du bureau, les clés sont les siennes.
pub fn handheld_line(line: KeptLine) -> KeptLine {
    KeptLine {
        key: line.key.map(|key| match key {
            "downloads:episodeLine" => "offline:lineEpisode",
            "downloads:episodeLineSeries" => "offline:lineEpisodeSeries",
            other => other,
        }),
        ..line
    }
}

/// « Se supprime dans 3 h », et sous un jour seulement ; plus loin, le jour et l'heure : l'app les écrit dans son fuseau.
pub fn deletion(at_seconds: i64, now_ms: i64, lang: &str) -> Option<OfflinePhrase> {
    const DAY_MS: i64 = 86_400_000;
    let left_ms = at_seconds.saturating_mul(1_000).saturating_sub(now_ms).max(0);
    #[allow(clippy::cast_precision_loss)]
    let time = duration_text(left_ms as f64, lang, DurationStyle::Delay)?;
    // Vingt-trois heures et cinquante-neuf minutes et demie en font vingt-quatre.
    (left_ms < DAY_MS - 30_000).then(|| phrase("downloads:autoDeleteScheduledIn").text("time", time))
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
