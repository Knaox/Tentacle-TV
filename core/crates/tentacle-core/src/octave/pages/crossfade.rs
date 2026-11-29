//! La « TRANSITION DOUCE » d'Octave — `shared/octave/engine/crossfadeRules.ts`,
//! `crossfadeSetting.ts`, `crossfadeControl.ts` : les règles PURES du fondu
//! enchaîné, communes à tous les moteurs audio.
//!
//! - Un VRAI fondu enchaîné : le suivant démarre AVANT la fin du courant, les
//!   deux sonnent ensemble, à puissance constante (cos² + sin² = 1).
//! - Seulement entre deux titres ENCHAÎNÉS par la file ; un geste coupe net.
//! - Jamais à l'intérieur d'un album écouté dans l'ordre : il s'enchaîne SANS
//!   BLANC, comme il a été mixé.
//! - La durée se plie aux titres : jamais plus d'un tiers du plus court des
//!   deux, et rien sous une seconde.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Bornes du réglage (s) : 0 = coupée, sinon de 2 à 12 s.
pub const CROSSFADE_MIN_S: i64 = 2;
pub const CROSSFADE_MAX_S: i64 = 12;
/// Le réglage d'un appareil qui n'a rien choisi : ALLUMÉE, à 5 s.
pub const CROSSFADE_DEFAULT_MS: f64 = 5_000.0;
/// La préférence de l'APPAREIL (durée du fondu en ms, « 0 » = coupée). ⚠️ Traverse le stockage : jamais renommée.
pub const CROSSFADE_STORAGE_KEY: &str = "tentacle_octave_crossfade";
/// En deçà, un fondu ne s'entend plus comme tel : enchaînement ordinaire.
const MIN_PLANNED_MS: f64 = 1_000.0;
/// La part de la largeur que prend le plus long fondu (12 s) dans le dessin.
const MAX_OVERLAP: f64 = 0.62;
const SAMPLES: usize = 24;

/// Une valeur lue (stockage, geste) → une durée valide en ms : 0, ou 2 000 à 12 000 par pas d'une seconde.
pub fn sanitize_crossfade_ms(value: f64) -> f64 {
    if !value.is_finite() || value <= 0.0 {
        return 0.0;
    }
    // `Math.round` : la demi-seconde monte.
    let seconds = (value / 1000.0 + 0.5).floor() as i64;
    (seconds.clamp(CROSSFADE_MIN_S, CROSSFADE_MAX_S) * 1000) as f64
}

/// La valeur gardée → la durée : rien de gardé (ou illisible) = le défaut allumé ; « 0 » = coupée.
pub fn stored_crossfade_ms(raw: Option<&str>) -> f64 {
    match raw.map(str::trim).filter(|raw| !raw.is_empty()) {
        None => CROSSFADE_DEFAULT_MS,
        Some(raw) => match raw.parse::<f64>() {
            Ok(value) if value.is_finite() => sanitize_crossfade_ms(value),
            _ => CROSSFADE_DEFAULT_MS,
        },
    }
}

/// Ce que la règle lit d'un titre.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FadeTrack {
    /// La clé de son album (identité), si on la connaît.
    pub album: Option<String>,
    pub disc: Option<f64>,
    pub number: Option<f64>,
    /// Sa durée la mieux connue (source, sinon titre), ms.
    pub duration_ms: Option<f64>,
}

/// `next` suit-il `current` DANS son album, dans l'ordre (même disque +1, ou premier titre du disque suivant) ?
pub fn continues_album(current: &FadeTrack, next: &FadeTrack) -> bool {
    let (Some(album), Some(other)) = (&current.album, &next.album) else {
        return false;
    };
    if album != other {
        return false;
    }
    let (current_disc, next_disc) = (current.disc.unwrap_or(1.0), next.disc.unwrap_or(1.0));
    // Numéros inconnus dans le même album : on le tient pour enchaîné (un blanc vaut mieux qu'un fondu dans un live).
    let (Some(current_number), Some(next_number)) = (current.number, next.number) else {
        return true;
    };
    (next_disc == current_disc && next_number == current_number + 1.0)
        || (next_disc == current_disc + 1.0 && next_number == 1.0)
}

/// La durée du fondu entre ces deux titres (ms) ; 0 : enchaînement ordinaire.
pub fn planned_crossfade_ms(setting_ms: f64, current: &FadeTrack, next: &FadeTrack) -> f64 {
    let wanted = sanitize_crossfade_ms(setting_ms);
    let (Some(current_ms), Some(next_ms)) = (current.duration_ms, next.duration_ms) else {
        return 0.0;
    };
    if wanted == 0.0 || continues_album(current, next) {
        return 0.0;
    }
    let planned = wanted.min(current_ms.min(next_ms) / 3.0).floor();
    if planned < MIN_PLANNED_MS { 0.0 } else { planned }
}

/// Le gain du titre qui PART à la fraction `x` du fondu (1 → 0).
pub fn fade_out_gain(x: f64) -> f64 {
    (x.clamp(0.0, 1.0) * std::f64::consts::FRAC_PI_2).cos()
}

/// Le gain du titre qui ARRIVE à la fraction `x` du fondu (0 → 1).
pub fn fade_in_gain(x: f64) -> f64 {
    (x.clamp(0.0, 1.0) * std::f64::consts::FRAC_PI_2).sin()
}

/// Les crans de la réglette, en secondes : 0 (coupée), puis chaque seconde de 2 à 12.
pub fn crossfade_stops() -> Vec<i64> {
    std::iter::once(0).chain(CROSSFADE_MIN_S..=CROSSFADE_MAX_S).collect()
}

fn stop_index(ms: f64) -> usize {
    let seconds = (sanitize_crossfade_ms(ms) / 1000.0) as i64;
    crossfade_stops().iter().position(|stop| *stop == seconds).unwrap_or(0)
}

/// La durée (ms) au point `x` (0 → 1) de la réglette, calée sur le cran le plus proche.
pub fn crossfade_at_position(x: f64) -> f64 {
    let stops = crossfade_stops();
    let clamped = if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 };
    let index = (clamped * (stops.len() - 1) as f64 + 0.5).floor() as usize;
    (stops.get(index).copied().unwrap_or(0) * 1000) as f64
}

/// Un cran de plus ou de moins.
pub fn crossfade_step(ms: f64, delta: i64) -> f64 {
    let stops = crossfade_stops();
    let index = (stop_index(ms) as i64 + delta.signum()).clamp(0, stops.len() as i64 - 1) as usize;
    (stops[index] * 1000) as f64
}

fn round1(value: f64) -> f64 {
    (value * 10.0 + 0.5).floor() / 10.0
}

/// Le réglage, tel que le contrôle le montre : sa durée, sa place sur la réglette, et le DESSIN du fondu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveCrossfadeView")]
pub struct CrossfadeView {
    pub ms: f64,
    /// La position (0 → 1) de la durée sur la réglette.
    pub position: f64,
    /// Le titre qui part : chemin SVG fermé vers le bas.
    pub outgoing: String,
    /// Le titre qui arrive.
    pub incoming: String,
    /// La largeur du chevauchement, en fraction de la largeur dessinée (0 : passage net).
    pub overlap: f64,
}

/// Les deux courbes du fondu dans un cadre `width` × `height` (origine en haut à gauche, plein volume en haut).
pub fn crossfade_view(ms: f64, width: f64, height: f64) -> CrossfadeView {
    let ms = sanitize_crossfade_ms(ms);
    let seconds = ms / 1000.0;
    let overlap = if seconds == 0.0 {
        0.0
    } else {
        seconds / CROSSFADE_MAX_S as f64 * MAX_OVERLAP
    };
    let start = width * (1.0 - overlap) / 2.0;
    let end = start + width * overlap;
    let y = |gain: f64| round1(height * (1.0 - gain));
    let mut outgoing = vec![
        format!("M0 {}", round1(height)),
        format!("L0 {}", y(1.0)),
        format!("L{} {}", round1(start), y(1.0)),
    ];
    let mut incoming = vec![format!("M{} {}", round1(start), round1(height))];
    for step in 0..=SAMPLES {
        let x = step as f64 / SAMPLES as f64;
        let at = round1(start + (end - start) * x);
        let (out_gain, in_gain) = if overlap == 0.0 {
            (
                if step == SAMPLES { 0.0 } else { 1.0 },
                if step == 0 { 0.0 } else { 1.0 },
            )
        } else {
            (fade_out_gain(x), fade_in_gain(x))
        };
        outgoing.push(format!("L{at} {}", y(out_gain)));
        incoming.push(format!("L{at} {}", y(in_gain)));
    }
    outgoing.extend([format!("L{} {}", round1(end), round1(height)), "Z".to_owned()]);
    incoming.extend([
        format!("L{} {}", round1(width), y(1.0)),
        format!("L{} {}", round1(width), round1(height)),
        "Z".to_owned(),
    ]);
    CrossfadeView {
        ms,
        position: stop_index(ms) as f64 / (crossfade_stops().len() - 1) as f64,
        outgoing: outgoing.join(" "),
        incoming: incoming.join(" "),
        overlap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(album: &str, disc: f64, number: f64, ms: f64) -> FadeTrack {
        FadeTrack {
            album: Some(album.to_owned()),
            disc: Some(disc),
            number: Some(number),
            duration_ms: Some(ms),
        }
    }

    #[test]
    fn a_read_value_is_off_or_between_two_and_twelve_seconds() {
        for (raw, clean) in [
            (0.0, 0.0),
            (-3.0, 0.0),
            (f64::NAN, 0.0),
            (400.0, 2_000.0),
            (2_499.0, 2_000.0),
            (2_500.0, 3_000.0),
            (5_000.0, 5_000.0),
            (60_000.0, 12_000.0),
        ] {
            assert_eq!(sanitize_crossfade_ms(raw), clean, "{raw}");
        }
    }

    #[test]
    fn a_device_that_never_chose_has_it_on_at_five_seconds() {
        assert_eq!(stored_crossfade_ms(None), 5_000.0);
        assert_eq!(stored_crossfade_ms(Some("  ")), 5_000.0);
        assert_eq!(stored_crossfade_ms(Some("abc")), 5_000.0);
        assert_eq!(stored_crossfade_ms(Some("0")), 0.0);
        assert_eq!(stored_crossfade_ms(Some("3000")), 3_000.0);
    }

    #[test]
    fn an_album_played_in_order_never_fades() {
        let (one, two) = (track("a", 1.0, 3.0, 200_000.0), track("a", 1.0, 4.0, 200_000.0));
        assert!(continues_album(&one, &two));
        assert_eq!(planned_crossfade_ms(5_000.0, &one, &two), 0.0);
        // Le premier titre du disque suivant.
        assert!(continues_album(&track("a", 1.0, 12.0, 1.0), &track("a", 2.0, 1.0, 1.0)));
        // Le même album, dans le désordre : un fondu.
        assert!(!continues_album(&two, &one));
        assert_eq!(planned_crossfade_ms(5_000.0, &two, &one), 5_000.0);
        // Numéros inconnus dans le même album : tenu pour enchaîné.
        let unnumbered = FadeTrack {
            number: None,
            ..one.clone()
        };
        assert!(continues_album(&unnumbered, &two));
        assert!(!continues_album(&one, &track("b", 1.0, 4.0, 1.0)));
    }

    #[test]
    fn the_duration_bends_to_the_tracks() {
        let other = |ms: f64| track("b", 1.0, 1.0, ms);
        let current = track("a", 1.0, 1.0, 240_000.0);
        assert_eq!(planned_crossfade_ms(12_000.0, &current, &other(240_000.0)), 12_000.0);
        // Jamais plus d'un tiers du plus court.
        assert_eq!(planned_crossfade_ms(12_000.0, &current, &other(20_000.0)), 6_666.0);
        // Rien sous une seconde.
        assert_eq!(planned_crossfade_ms(5_000.0, &current, &other(2_900.0)), 0.0);
        assert_eq!(planned_crossfade_ms(0.0, &current, &other(240_000.0)), 0.0);
        let unknown = FadeTrack {
            duration_ms: None,
            ..other(1.0)
        };
        assert_eq!(planned_crossfade_ms(5_000.0, &current, &unknown), 0.0);
    }

    #[test]
    fn the_two_gains_keep_constant_power() {
        for step in 0..=10 {
            let x = f64::from(step) / 10.0;
            let power = fade_out_gain(x).powi(2) + fade_in_gain(x).powi(2);
            assert!((power - 1.0).abs() < 1e-12);
        }
        assert_eq!(fade_out_gain(-1.0), 1.0);
        assert!(fade_in_gain(2.0) > 0.999_999);
    }

    #[test]
    fn the_slider_has_a_stop_per_second() {
        assert_eq!(crossfade_stops(), [0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        assert_eq!(crossfade_at_position(0.0), 0.0);
        assert_eq!(crossfade_at_position(1.0), 12_000.0);
        assert_eq!(crossfade_at_position(0.05), 2_000.0);
        assert_eq!(crossfade_step(0.0, 1), 2_000.0);
        assert_eq!(crossfade_step(2_000.0, -1), 0.0);
        assert_eq!(crossfade_step(12_000.0, 1), 12_000.0);
    }

    #[test]
    fn the_drawing_follows_the_duration() {
        let off = crossfade_view(0.0, 100.0, 40.0);
        assert_eq!((off.overlap, off.position), (0.0, 0.0));
        assert!(off.outgoing.starts_with("M0 40 L0 0 L50 0") && off.outgoing.ends_with("L50 40 Z"));
        let full = crossfade_view(12_000.0, 100.0, 40.0);
        assert_eq!((full.overlap, full.position), (0.62, 1.0));
        assert!(full.incoming.starts_with("M19 40 L19 40"));
        assert!(full.incoming.ends_with("L100 0 L100 40 Z"));
    }
}
