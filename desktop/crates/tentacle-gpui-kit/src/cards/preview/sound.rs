//! Le SON des aperçus, retenu sur l'appareil comme la référence (`previewSettings.ts`, clés qui
//! traversent le stockage, jamais renommées) : coupé ou non (`tentacle_trailer_preview_muted`,
//! `"1"` / `"0"`, son ALLUMÉ par défaut), le volume (`tentacle_trailer_preview_volume`, 0 à 1 au
//! centième, 0,6 par défaut). Seul l'écart au défaut est écrit. Un banc est toujours muet.
use gpui::App;

use crate::device;

const MUTED_KEY: &str = "tentacle_trailer_preview_muted";
const VOLUME_KEY: &str = "tentacle_trailer_preview_volume";
/// `TRAILER_PREVIEW_TIMING.volume`.
pub const DEFAULT_VOLUME: f64 = 0.6;

fn bench_silent() -> bool {
    std::env::var_os("TENTACLE_MUTE").is_some()
}

/// Le drapeau gardé (`createDeviceFlag`) : `"1"` vrai, `"0"` faux, le reste le défaut.
pub fn flag_of(raw: Option<&str>, default: bool) -> bool {
    match raw {
        Some("1") => true,
        Some("0") => false,
        _ => default,
    }
}

/// Le niveau gardé (`createDeviceLevel`) : un nombre fini, borné et arrondi au centième.
pub fn level_of(raw: Option<&str>, default: f64) -> f64 {
    raw.and_then(|text| text.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite())
        .map_or(default, clamp_level)
}

fn clamp_level(value: f64) -> f64 {
    ((value * 100.0).round() / 100.0).clamp(0.0, 1.0)
}

/// Les aperçus sont-ils coupés ?
pub fn muted(cx: &App) -> bool {
    bench_silent() || flag_of(device::get(MUTED_KEY, cx).as_deref(), false)
}

pub fn set_muted(muted: bool, cx: &App) {
    if muted {
        device::set(MUTED_KEY, "1", cx);
    } else {
        device::remove(MUTED_KEY, cx);
    }
}

/// Le volume des aperçus (0 à 1).
pub fn volume(cx: &App) -> f64 {
    level_of(device::get(VOLUME_KEY, cx).as_deref(), DEFAULT_VOLUME)
}

pub fn set_volume(volume: f64, cx: &App) {
    let volume = clamp_level(volume);
    if (volume - DEFAULT_VOLUME).abs() < f64::EPSILON {
        device::remove(VOLUME_KEY, cx);
    } else {
        device::set(VOLUME_KEY, &volume.to_string(), cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stored_values_read_like_the_reference() {
        assert!(flag_of(Some("1"), false));
        assert!(!flag_of(Some("0"), true));
        assert!(!flag_of(Some("oui"), false));
        assert_eq!(level_of(Some("0.35"), DEFAULT_VOLUME), 0.35);
        assert_eq!(level_of(Some("2"), DEFAULT_VOLUME), 1.0);
        assert_eq!(level_of(Some("0.123"), DEFAULT_VOLUME), 0.12);
        assert_eq!(level_of(Some("NaN"), DEFAULT_VOLUME), DEFAULT_VOLUME);
        assert_eq!(level_of(None, DEFAULT_VOLUME), DEFAULT_VOLUME);
    }
}
