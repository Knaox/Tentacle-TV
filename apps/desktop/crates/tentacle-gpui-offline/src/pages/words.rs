//! LES MOTS d'un titre en route ou gardé : son nom, son état, sa version, sa taille.
use tentacle_client::{OfflineListEntry, OfflineStatus, kept_line};
use tentacle_gpui_kit::{i18n, t};

use crate::format;
use crate::queue::outlook::{cut, preparing};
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

/// La taille d'un titre : attendue pendant son transfert, réelle ensuite.
pub fn size_of(entry: &OfflineListEntry) -> i64 {
    entry.file.expected_size.unwrap_or(0).max(entry.file.bytes_done).max(0)
}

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

/// Pourquoi un titre n'est pas arrivé (les codes du moteur, stables).
pub fn reason(code: Option<&str>) -> String {
    i18n::tr(match code {
        Some("disk-full") => "downloads:errorDiskFull",
        Some("integrity") => "downloads:errorIntegrity",
        Some("unavailable") => "downloads:errorUnavailable",
        Some("io") => "downloads:errorIo",
        Some("finalize") => "downloads:errorFinalize",
        Some("audio") => "downloads:errorAudio",
        Some("missing") => "downloads:errorMissing",
        _ => "downloads:errorUnexpected",
    })
}

/// Où en est un titre de la file, en mots de tous les jours.
pub fn state(entry: &OfflineListEntry, rates: &Rates, now: std::time::Instant) -> String {
    let file = &entry.file;
    match file.status {
        OfflineStatus::Downloading if file.phase.as_deref() == Some("finalize") => {
            i18n::tr("downloads:statusFinalizing")
        }
        OfflineStatus::Downloading if preparing(entry) => i18n::tr("downloads:statusPreparing"),
        OfflineStatus::Downloading => {
            let rate = rates.of(file.id, now);
            let left =
                (file.expected_size.zip(rate)).map(|(total, rate)| (total - file.bytes_done).max(0) as f64 / rate);
            pace(rate, left).unwrap_or_else(|| i18n::tr("mueDownloads:running"))
        }
        OfflineStatus::Queued => i18n::tr("downloads:statusQueued"),
        OfflineStatus::Paused if cut(entry) => i18n::tr("mueDownloads:rowCut"),
        OfflineStatus::Paused => i18n::tr("downloads:statusPaused"),
        OfflineStatus::Error => {
            let reason = reason(file.error_code.as_deref());
            match file.next_retry_at {
                Some(_) => t!("mueDownloads:rowAgain", reason = reason),
                None => reason,
            }
        }
        OfflineStatus::Complete => i18n::tr("downloads:statusComplete"),
        OfflineStatus::Canceled => i18n::tr("downloads:statusCanceled"),
    }
}
