//! LE DÉBIT d'un transfert est mesuré par la règle du moteur ; ici, son horloge et les mots du temps qui reste.
use std::sync::LazyLock;
use std::time::Instant;

use tentacle_gpui_kit::{i18n, t};

pub use tentacle_core::offline::shelf::rates::Rates;

static START: LazyLock<Instant> = LazyLock::new(Instant::now);

/// L'heure des relevés : des millisecondes qui ne reculent pas.
pub fn now_ms() -> u64 {
    u64::try_from(START.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// « 6 min restantes ». PUR.
pub fn left_label(seconds: f64) -> String {
    let minutes = (seconds / 60.0).round() as u32;
    match minutes {
        0 => i18n::tr("downloads:timeLeftSeconds"),
        1..=59 => t!("downloads:timeLeftMinutes", minutes = minutes),
        _ => t!(
            "downloads:timeLeftHours",
            hours = minutes / 60,
            minutes = format!("{:02}", minutes % 60)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_left_is_rounded_to_what_one_reads() {
        assert!(left_label(360.0).starts_with('6'));
        assert!(left_label(3_720.0).contains("02"));
        assert!(!left_label(12.0).contains('0'));
    }
}
