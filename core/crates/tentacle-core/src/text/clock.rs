//! L'HORLOGE D'UN MÉDIA — « 1:05:09 », « 4:07 » : la position et la durée d'une vidéo ou d'un
//! morceau, telles que les lecteurs les écrivent. Une seule règle pour toutes les apps : elle
//! était recopiée dans le web (`playerControls/utils.ts` › `formatDuration`, le miroir), la TV
//! (`formatClock.ts`), le mobile (Octave, `SeekBar.tsx`) et deux fois dans le bureau (le lecteur,
//! Octave) — audit H-10 de la vague 4H.
//!
//! - les heures n'apparaissent qu'à partir d'une heure, sans zéro devant (`1:05:09`) ; sous une
//!   heure, les minutes sans zéro devant et les secondes sur deux chiffres (`4:07`) ;
//! - les secondes sont TRONQUÉES (une position à 4,9 s s'écrit `0:04`) ;
//! - une valeur négative, infinie ou `NaN` s'écrit `0:00` (jamais un « -1:59 » ni un plantage).

/// « h:mm:ss » au-delà d'une heure, sinon « m:ss » — la position ou la durée en SECONDES.
pub fn media_clock(seconds: f64) -> String {
    let seconds = if seconds.is_finite() && seconds >= 0.0 {
        seconds
    } else {
        0.0
    };
    // Une durée au-delà de `u64::MAX` secondes n'existe pas ; `as` sature, sans paniquer.
    let total = seconds.floor() as u64;
    let (hours, minutes, rest) = (total / 3600, (total % 3600) / 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{rest:02}")
    } else {
        format!("{minutes}:{rest:02}")
    }
}

/// Comme `media_clock`, depuis des MILLISECONDES (Octave, `positionMs`) ; une durée encore
/// inconnue (`None`, ou illisible) s'écrit « –:–– », la marque d'attente des lecteurs.
pub fn media_clock_ms(ms: Option<f64>) -> String {
    match ms.filter(|ms| ms.is_finite() && *ms >= 0.0) {
        Some(ms) => media_clock(ms / 1000.0),
        None => UNKNOWN_CLOCK.to_owned(),
    }
}

/// La marque d'une durée pas encore connue (tiret demi-cadratin, deux tirets).
pub const UNKNOWN_CLOCK: &str = "–:––";

#[cfg(test)]
#[path = "clock_tests.rs"]
mod tests;
