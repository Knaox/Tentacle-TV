//! LE RYTHME du rapport d'écoute d'une app qui passe DERRIÈRE — portage de `playbackReports.ts` (lot « bat », 08/11).
//!
//! Chaque rapport réveille le modem, et un modem 4G réveillé toutes les dix secondes ne s'endort jamais. App devant : une
//! progression toutes les 15 s. App derrière : une par minute, partie avec le BATTEMENT du canal du serveur (sa réponse
//! au `ping`, toutes les 30 s : le modem est déjà réveillé). Sans battement depuis 45 s, elle reprend son propre délai ;
//! avec, un secours à 95 s si le battement venait à manquer. PUR.

pub const PROGRESS_EVERY_MS: f64 = 15_000.0;
/// App derrière : personne ne regarde la barre de ce titre-ci.
const BEHIND_EVERY_MS: f64 = 60_000.0;
/// Un battement emporte la progression dès qu'elle a presque une minute (battements à 30 s, gigue comprise).
pub const BEAT_CARRIES_MS: f64 = BEHIND_EVERY_MS - 5_000.0;
const BEAT_ALIVE_MS: f64 = 45_000.0;
const BEAT_FALLBACK_MS: f64 = 95_000.0;

/// Le délai entre deux progressions, à cet instant.
pub fn progress_every_ms(behind: bool, last_beat_at: Option<f64>, now_ms: f64) -> f64 {
    if !behind {
        return PROGRESS_EVERY_MS;
    }
    if last_beat_at.is_some_and(|at| now_ms - at <= BEAT_ALIVE_MS) {
        BEAT_FALLBACK_MS
    } else {
        BEHIND_EVERY_MS
    }
}

#[cfg(test)]
mod tests {
    use super::{BEAT_FALLBACK_MS, BEHIND_EVERY_MS, PROGRESS_EVERY_MS, progress_every_ms};

    #[test]
    fn in_front_every_fifteen_seconds_behind_every_minute_or_with_the_beat() {
        assert_eq!(progress_every_ms(false, Some(0.0), 1_000.0), PROGRESS_EVERY_MS);
        assert_eq!(progress_every_ms(true, None, 1_000.0), BEHIND_EVERY_MS);
        assert_eq!(progress_every_ms(true, Some(0.0), 45_000.0), BEAT_FALLBACK_MS);
        assert_eq!(
            progress_every_ms(true, Some(0.0), 45_001.0),
            BEHIND_EVERY_MS,
            "le canal s'est tu"
        );
    }
}
