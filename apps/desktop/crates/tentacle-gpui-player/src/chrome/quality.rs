//! Les MOTS du menu « Qualité » (`TrackSelector.tsx` › `QualityOption`) et de la vitesse
//! (`playbackRates.ts`) : libellés des paliers, définition de la source, débit en pastille.

use tentacle_client::{QualityKey, SourceResolution};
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

/// Le libellé d'un palier : ses clés sont des clés i18n de l'espace `player`.
pub fn preset_label(key: QualityKey) -> String {
    match key {
        QualityKey::Original => t!("player:original"),
        _ => t!(&format!("player:{}", key.as_str())),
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

/// « 8 Mbps », « 3.5 Mbps » : la pastille de la référence (`formatBitrateMbps`).
pub fn bitrate_chip(bps: f64) -> String {
    let mbps = bps / 1_000_000.0;
    let rounded = if mbps >= 10.0 {
        mbps.round()
    } else {
        (mbps * 10.0).round() / 10.0
    };
    format!("{rounded} Mbps")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chip_reads_like_the_reference() {
        assert_eq!(bitrate_chip(8_000_000.0), "8 Mbps");
        assert_eq!(bitrate_chip(3_500_000.0), "3.5 Mbps");
        assert_eq!(bitrate_chip(1_100_000.0), "1.1 Mbps");
        assert_eq!(bitrate_chip(12_400_000.0), "12 Mbps");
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
