//! L'horloge d'un média : la parité avec le web (`playerControls/utils.ts` › `formatDuration`,
//! cas communs `core/parity/text/mediaClock.cases.json`), puis ce que le TypeScript ne dit pas.

use super::{UNKNOWN_CLOCK, media_clock, media_clock_ms};
use crate::parity;

#[test]
fn the_clock_matches_the_web_player() {
    let cases = parity::load::<Option<f64>, String>("text/mediaClock.cases.json");
    assert!(cases.len() >= 20, "le jeu de cas communs est trop mince");
    for case in cases {
        // `NaN` et les infinis ne passent pas par JSON : le harnais les écrit `null`.
        assert_eq!(
            media_clock(case.input.unwrap_or(f64::NAN)),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[test]
fn milliseconds_read_like_seconds_and_an_unknown_length_waits() {
    assert_eq!(media_clock_ms(Some(3_909_000.0)), "1:05:09");
    assert_eq!(media_clock_ms(Some(247_999.0)), "4:07");
    assert_eq!(media_clock_ms(Some(0.0)), "0:00");
    assert_eq!(media_clock_ms(None), UNKNOWN_CLOCK);
    assert_eq!(media_clock_ms(Some(-1.0)), UNKNOWN_CLOCK);
    assert_eq!(media_clock_ms(Some(f64::NAN)), UNKNOWN_CLOCK);
}

#[test]
fn absurd_lengths_never_panic() {
    assert_eq!(media_clock(f64::INFINITY), "0:00");
    assert_eq!(media_clock(-0.0), "0:00");
    assert_eq!(media_clock(1e300), media_clock(u64::MAX as f64));
}
