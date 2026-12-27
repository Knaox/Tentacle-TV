//! L'ÉCRAN D'UN TÉLÉPHONE ANDROID calé sur la cadence du film : 24 images par seconde ne tombent pas juste sur 60 Hz, et
//! l'œil voit la saccade. L'app dit les modes de son écran, le moteur dit lequel demander ; iOS s'en charge seul.
//!
//! La règle (Damien, 07/10) : le MEILLEUR MULTIPLE de la cadence que l'écran sait faire, dans sa définition courante.
//! « Meilleur » se mesure : l'écart de chaque image à l'écran, en temps. Un multiple exact vaut 0 ; à égalité, la fréquence
//! la plus haute. D'où 24 → 120 Hz plutôt que 72 ; sans multiple exact, le plus proche : 24 sur 60/90 → 90 (2,8 ms
//! contre 8,3), 25 sur 60/72/90/120 → 120. Cadence inconnue : la fréquence la plus haute.
//!
//! Mesuré sur un OPPO Find X3 Pro (ColorOS 14) : sans demande, toute vidéo y tombe à 60 Hz.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Une cadence hors de ces bornes est une donnée fausse : mieux vaut ne rien basculer que de travers.
const PLAUSIBLE_FPS: std::ops::RangeInclusive<f64> = 5.0..=480.0;
/// « Exact » à 0,15 % près : au-dessus de l'écart NTSC (1000/1001), bien en dessous de ce qui sépare 24 de 25.
const EXACT: f64 = 0.0015;
/// Deux écarts à moins de ceci l'un de l'autre se valent (millisecondes).
const SAME_GAP_MS: f64 = 0.05;

/// Un mode d'affichage, tel qu'Android le décrit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ScreenMode {
    pub id: f64,
    pub width: f64,
    pub height: f64,
    pub refresh_rate: f64,
}

/// La cadence du film : `RealFrameRate`, la seule exacte (23,976 et non 23,81), sinon `AverageFrameRate`.
pub fn film_frame_rate(streams: &[Value]) -> Option<f64> {
    let video = streams
        .iter()
        .find(|stream| stream.get("Type").and_then(Value::as_str) == Some("Video"))?;
    let rate = |key: &str| {
        video
            .get(key)
            .and_then(Value::as_f64)
            .filter(|fps| PLAUSIBLE_FPS.contains(fps))
    };
    rate("RealFrameRate").or_else(|| rate("AverageFrameRate"))
}

/// L'écart d'une image à l'écran, en millisecondes ; 0 : multiple exact.
fn gap_ms(refresh_rate: f64, fps: f64) -> f64 {
    let ratio = refresh_rate / fps;
    let times = ratio.round().max(1.0);
    if (refresh_rate - times * fps).abs() <= EXACT * times * fps {
        return 0.0;
    }
    (ratio - times).abs() / refresh_rate * 1000.0
}

/// Le mode à demander ; `None` : l'écran est inconnu, le téléphone décide.
pub fn screen_mode(modes: &[ScreenMode], current: Option<f64>, fps: Option<f64>) -> Option<ScreenMode> {
    let current = modes.iter().find(|mode| Some(mode.id) == current)?;
    let same_size = modes
        .iter()
        .filter(|mode| mode.width == current.width && mode.height == current.height);
    let fps = fps.filter(|fps| *fps > 0.0);
    let mut best: Option<(f64, ScreenMode)> = None;
    for mode in same_size {
        let gap = fps.map_or(0.0, |fps| gap_ms(mode.refresh_rate, fps));
        let wins = best.is_none_or(|(least, kept)| {
            gap < least - SAME_GAP_MS || ((gap - least).abs() <= SAME_GAP_MS && mode.refresh_rate > kept.refresh_rate)
        });
        if wins {
            best = Some((gap, *mode));
        }
    }
    best.map(|(_, mode)| mode)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn modes(list: &[(f64, f64, f64)]) -> Vec<ScreenMode> {
        let mode = |(id, width, refresh_rate): &(f64, f64, f64)| ScreenMode {
            id: *id,
            width: *width,
            height: width * 2.2,
            refresh_rate: *refresh_rate,
        };
        list.iter().map(mode).collect()
    }

    /// Les modes relevés sur l'OPPO Find X3 Pro.
    fn oppo() -> Vec<ScreenMode> {
        modes(&[
            (1.0, 1080.0, 120.0),
            (2.0, 1080.0, 60.0),
            (3.0, 1080.0, 72.0),
            (4.0, 1080.0, 90.0),
            (5.0, 1440.0, 60.0),
            (8.0, 1440.0, 120.0),
        ])
    }

    fn chosen(modes: &[ScreenMode], current: f64, fps: Option<f64>) -> Option<f64> {
        screen_mode(modes, Some(current), fps).map(|mode| mode.id)
    }

    #[test]
    fn the_best_multiple_wins_in_the_size_of_the_screen() {
        assert_eq!(chosen(&oppo(), 2.0, None), Some(1.0));
        assert_eq!(chosen(&oppo(), 5.0, None), Some(8.0));
        assert_eq!(chosen(&oppo(), 2.0, Some(23.976)), Some(1.0));
        assert_eq!(
            chosen(&modes(&[(1.0, 1080.0, 24.0), (2.0, 1080.0, 60.0)]), 2.0, Some(23.976)),
            Some(1.0)
        );
        assert_eq!(
            chosen(&modes(&[(1.0, 1080.0, 60.0), (2.0, 1080.0, 72.0)]), 1.0, Some(24.0)),
            Some(2.0)
        );
        assert_eq!(
            chosen(&modes(&[(1.0, 1080.0, 30.0), (2.0, 1080.0, 60.0)]), 1.0, Some(30.0)),
            Some(2.0)
        );
    }

    #[test]
    fn without_an_exact_multiple_the_least_gap_wins() {
        let up_to_90 = modes(&[(1.0, 1080.0, 60.0), (2.0, 1080.0, 90.0)]);
        assert_eq!(chosen(&up_to_90, 1.0, Some(23.976)), Some(2.0));
        // 72 et 120 Hz se valent pour 25 images par seconde : le plus haut des deux.
        assert_eq!(chosen(&oppo(), 2.0, Some(25.0)), Some(1.0));
        let odd = modes(&[(1.0, 1080.0, 60.0), (2.0, 1080.0, 75.0), (3.0, 1080.0, 90.0)]);
        assert_eq!(chosen(&odd, 1.0, Some(24.0)), Some(2.0));
    }

    #[test]
    fn an_unknown_screen_is_left_alone() {
        assert_eq!(screen_mode(&oppo(), None, Some(24.0)), None);
        assert_eq!(chosen(&oppo(), 99.0, Some(24.0)), None);
    }

    #[test]
    fn the_exact_rate_of_the_film_comes_first_and_a_wrong_one_is_refused() {
        let stream =
            |real: f64, average: f64| [json!({ "Type": "Video", "RealFrameRate": real, "AverageFrameRate": average })];
        assert_eq!(film_frame_rate(&stream(23.976, 23.81)), Some(23.976));
        assert_eq!(film_frame_rate(&stream(90_000.0, 25.0)), Some(25.0));
        assert_eq!(film_frame_rate(&stream(0.0, 0.0)), None);
        assert_eq!(film_frame_rate(&[json!({ "Type": "Audio" })]), None);
    }
}
