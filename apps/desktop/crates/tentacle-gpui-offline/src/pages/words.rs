//! LES MOTS d'un titre en route ou gardé : son nom, son état, sa version, sa taille.
use tentacle_client::{OfflineListEntry, OfflineStatus, kept_line};
use tentacle_core::offline::shelf::queue::{OfflineRowState, plain_state};
use tentacle_core::offline::shelf::words::{self, OfflinePhrase, OfflinePhraseValue, Place};
use tentacle_gpui_kit::{i18n, t};

use crate::format;
use crate::queue::rate::{Rates, left_label};

/// Les tailles s'écrivent à la virgule en français.
pub fn size(bytes: i64) -> String {
    format::bytes(Some(bytes), i18n::current_lang().code() == "fr")
}

/// « S2 · É5 — titre » sous sa série, la série devant hors d'elle ; un film, son titre (règle du moteur).
pub fn name(entry: &OfflineListEntry, in_series: bool) -> String {
    let line = kept_line(entry, in_series);
    match line.key {
        Some(key) => t!(
            key,
            series = line.series,
            season = line.season,
            episode = line.episode,
            title = line.title
        ),
        None => line.title,
    }
}

/// « Original » ou « Allégé 720p ».
pub fn variant(entry: &OfflineListEntry) -> String {
    match &entry.file.preset {
        Some(preset) => format!(
            "{} {}p",
            i18n::tr("downloads:variantLight"),
            preset.trim_start_matches('p')
        ),
        None => i18n::tr("downloads:variantOriginal"),
    }
}

/// La taille d'un titre : attendue pendant son transfert, réelle ensuite (règle du moteur).
pub use tentacle_core::offline::shelf::kept::size_of;

/// La part transférée, de 0 à 1 ; `None` sans taille attendue.
pub fn share(entry: &OfflineListEntry) -> Option<f32> {
    let total = entry.file.expected_size.filter(|total| *total > 0)?;
    Some((entry.file.bytes_done as f32 / total as f32).clamp(0.0, 1.0))
}

/// « 64 % ».
pub fn percent(share: f32) -> String {
    t!("mueDetail:transferPercent", percent = (share * 100.0).floor())
}

/// Le temps qui reste et le débit, quand ils sont mesurés.
pub fn pace(rate: Option<f64>, seconds: Option<f64>) -> Option<String> {
    let rate = rate?;
    let speed = t!("downloads:transferRate", rate = size(rate as i64));
    Some(match seconds {
        Some(seconds) => format!("{}, {speed}", left_label(seconds)),
        None => speed,
    })
}

/// Une phrase du moteur, dans la langue de l'app.
fn said(phrase: &OfflinePhrase) -> String {
    let values: Vec<(&str, String)> = (phrase.params.iter())
        .map(|(name, value)| {
            let text = match value {
                OfflinePhraseValue::Number(number) => number.to_string(),
                OfflinePhraseValue::Text(text) => text.clone(),
                OfflinePhraseValue::Phrase(phrase) => said(phrase),
            };
            (name.as_str(), text)
        })
        .collect();
    i18n::tr_with(&phrase.key, &values)
}

/// Pourquoi un titre n'est pas arrivé (règle du moteur).
pub fn reason(code: Option<&str>) -> String {
    said(&words::failure(code, Place::Computer))
}

/// Où en est un titre de la file, en mots de tous les jours : le débit et le temps s'ils sont mesurés, sinon la phrase
/// du moteur.
pub fn state(entry: &OfflineListEntry, rates: &Rates, now: u64) -> String {
    let file = &entry.file;
    match file.status {
        OfflineStatus::Complete => return i18n::tr("downloads:statusComplete"),
        OfflineStatus::Canceled => return i18n::tr("downloads:statusCanceled"),
        _ => {}
    }
    let state = plain_state(entry);
    if state == OfflineRowState::Running {
        let rate = rates.of(file.id, now);
        let left = (file.expected_size.zip(rate)).map(|(total, rate)| (total - file.bytes_done).max(0) as f64 / rate);
        if let Some(pace) = pace(rate, left) {
            return pace;
        }
    }
    let again = file.next_retry_at.is_some();
    said(&words::state(
        state,
        None,
        file.error_code.as_deref(),
        again,
        Place::Computer,
    ))
}
