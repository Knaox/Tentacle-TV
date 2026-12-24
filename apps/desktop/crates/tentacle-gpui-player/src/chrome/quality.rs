//! Les MOTS du menu « Qualité » et de la vitesse : le nom d'un palier, ce qu'il coûte au réseau, la définition de la
//! source. PUR.

use tentacle_client::{QualityKey, SourceQuality, SourceResolution};
use tentacle_gpui_kit::t;

/// Les paliers de vitesse de la référence.
pub const PLAYBACK_RATES: [f64; 11] = [0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 3.5, 4.0];

/// « 0.5x », « 1x », « 1.25x » : deux décimales au plus, sans zéro de queue.
pub fn format_rate(rate: f64) -> String {
    format!("{}x", (rate * 100.0).round() / 100.0)
}

/// Le palier est-il la vitesse normale ?
pub fn is_normal_rate(rate: f64) -> bool {
    (rate - 1.0).abs() < 0.001
}

/// Le nom d'un palier : sa définition. Deux paliers en 1080p se distinguent par `promise`.
pub fn preset_label(key: QualityKey) -> String {
    match key {
        QualityKey::Original => t!("player:chrome.choices.original"),
        QualityKey::Quality1080pHigh => t!("player:quality1080p"),
        _ => t!(&format!("player:{}", key.as_str())),
    }
}

/// Ce qu'on en verra.
pub fn promise(key: QualityKey) -> String {
    match key {
        QualityKey::Original => t!("player:chrome.choices.originalDetail"),
        _ => t!(&format!("player:chrome.choices.{}", key.as_str())),
    }
}

/// « 4K », « 1080p », « 720p », « SD » : les noms de la référence (`SourceResolution`).
pub fn resolution_label(resolution: SourceResolution) -> &'static str {
    match resolution {
        SourceResolution::Uhd => "4K",
        SourceResolution::FullHd => "1080p",
        SourceResolution::Hd => "720p",
        SourceResolution::Sd => "SD",
    }
}

/// Les marques du fichier : sa définition, ses plages.
pub fn source_marks(source: SourceQuality) -> Vec<&'static str> {
    let ranges = [
        ("Dolby Vision", source.is_dolby_vision),
        ("HDR", source.is_hdr && !source.is_dolby_vision),
        ("Atmos", source.is_dolby_atmos),
    ];
    let ranges = ranges.into_iter().filter(|(_, has)| *has).map(|(name, _)| name);
    source
        .resolution
        .map(resolution_label)
        .into_iter()
        .chain(ranges)
        .collect()
}

/// Un débit, dit en ce qu'une heure consomme : « 3,6 Go », « 495 Mo » — le nombre, et s'il est en gigaoctets.
fn per_hour(bps: f64) -> (String, bool) {
    let bytes = bps / 8.0 * 3600.0;
    let giga = bytes / 1e9;
    if giga >= 9.95 {
        (format!("{giga:.0}"), true)
    } else if giga >= 0.995 {
        (format!("{giga:.1}"), true)
    } else {
        (format!("{:.0}", (bytes / 1e7).round() * 10.0), false)
    }
}

/// « 3,6 Go par heure ».
pub fn hourly(bps: f64) -> String {
    let (size, giga) = per_hour(bps);
    let size = if tentacle_gpui_kit::i18n::current_lang().code() == "fr" {
        size.replace('.', ",")
    } else {
        size
    };
    if giga {
        t!("player:chrome.choices.perHour", size = size)
    } else {
        t!("player:chrome.choices.perHourSmall", size = size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_is_told_by_what_an_hour_takes() {
        assert_eq!(per_hour(8_000_000.0), ("3.6".into(), true));
        assert_eq!(per_hour(40_000_000.0), ("18".into(), true));
        assert_eq!(per_hour(1_100_000.0), ("500".into(), false));
        assert_eq!(per_hour(2_500_000.0), ("1.1".into(), true));
    }

    #[test]
    fn the_file_says_its_best_range_only() {
        let source = |is_hdr: bool, is_dolby_vision: bool| SourceQuality {
            resolution: Some(SourceResolution::Uhd),
            is_hdr,
            is_dolby_vision,
            is_dolby_atmos: true,
        };
        assert_eq!(source_marks(source(true, true)), ["4K", "Dolby Vision", "Atmos"]);
        assert_eq!(source_marks(source(true, false)), ["4K", "HDR", "Atmos"]);
    }

    #[test]
    fn rates_read_like_the_reference() {
        assert_eq!(format_rate(1.0), "1x");
        assert_eq!(format_rate(0.5), "0.5x");
        assert_eq!(format_rate(1.25), "1.25x");
        assert!(is_normal_rate(1.0));
        assert!(!is_normal_rate(1.25));
        assert_eq!(PLAYBACK_RATES.len(), 11);
    }
}
