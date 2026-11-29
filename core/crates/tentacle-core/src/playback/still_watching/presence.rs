//! Les CADENCES du lecteur autour de « Vous regardez encore ? » — ce que chaque lecteur tenait
//! lui-même (api-client `useStillWatching.ts`, web `useStillWatchingActivity.ts`, recopiés par le
//! bureau GPUI) : le battement, la reprise d'un enchaînement, le mouvement du pointeur (audit H-10).

use super::{StillWatchingSession, initial_still_watching_session};

/// `TICK_MS` : le lecteur redonne ses faits au minuteur une fois par seconde.
pub const STILL_WATCHING_TICK_MS: f64 = 1_000.0;
/// `REENTRY_RESET_MS` : hors du lecteur plus longtemps que ceci, ce n'est plus un enchaînement —
/// le compteur repart.
pub const STILL_WATCHING_REENTRY_RESET_MS: f64 = 60_000.0;
/// `POINTER_MOVE_THROTTLE_MS` : le mouvement du pointeur ne compte qu'une fois par seconde.
pub const STILL_WATCHING_POINTER_THROTTLE_MS: f64 = 1_000.0;

/// La séance d'un lecteur qui s'ouvre : celle du lecteur d'avant s'il s'est fermé il y a au plus
/// une minute (un épisode qui en enchaîne un autre garde le temps compté), sinon une neuve.
pub fn still_watching_reentry(previous: Option<(StillWatchingSession, f64)>, now: f64) -> StillWatchingSession {
    match previous {
        Some((session, closed_at)) if now - closed_at <= STILL_WATCHING_REENTRY_RESET_MS => session,
        _ => initial_still_watching_session(),
    }
}

/// Un mouvement du pointeur compte-t-il comme une présence ? Pas moins d'une seconde après le
/// dernier qui a compté.
pub fn still_watching_move_counts(last_counted: Option<f64>, now: f64) -> bool {
    last_counted.is_none_or(|at| now - at >= STILL_WATCHING_POINTER_THROTTLE_MS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::still_watching::still_watching_continue;

    #[test]
    fn a_player_reopened_within_the_minute_keeps_the_counted_time() {
        let counted = still_watching_continue(5_000.0);
        assert_eq!(still_watching_reentry(Some((counted, 10_000.0)), 70_000.0), counted);
        assert_eq!(
            still_watching_reentry(Some((counted, 10_000.0)), 70_001.0),
            initial_still_watching_session(),
            "plus d'une minute : une vraie rentrée"
        );
        assert_eq!(still_watching_reentry(None, 0.0), initial_still_watching_session());
    }

    #[test]
    fn the_pointer_counts_once_a_second() {
        assert!(still_watching_move_counts(None, 0.0));
        assert!(!still_watching_move_counts(Some(1_000.0), 1_999.0));
        assert!(still_watching_move_counts(Some(1_000.0), 2_000.0));
    }
}
