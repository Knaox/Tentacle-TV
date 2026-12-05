//! Les RACCOURCIS du lecteur de bande-annonce (M-11). Ceux du lecteur (`stage/input.rs`) moins ce
//! qui n'a pas de sens pour une bande-annonce (épisodes, incrustation), plus le SON — « on peut pas
//! changer le son actuellement, c'est très perturbant » : ↑ / ↓ et M, comme le lecteur web.
//!
//! Espace ou K : lecture / pause · ← / → : −10 s / +10 s · ↑ / ↓ : volume ±10 % · M : couper ou
//! rétablir le son · F : plein écran · Échap : quitte le plein écran, sinon ferme.

/// Le pas d'un saut : une bande-annonce dure deux minutes, ±10 s dans les deux sens.
pub(crate) const SKIP_SECONDS: f64 = 10.0;
/// Le pas du volume au clavier.
pub(crate) const VOLUME_STEP: f64 = 0.1;

/// Ce qu'une touche demande. Pur : la table des raccourcis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum KeyIntent {
    TogglePause,
    Skip(f64),
    Volume(f64),
    ToggleMute,
    Fullscreen,
    Escape,
}

pub(crate) fn key_intent(key: &str) -> Option<KeyIntent> {
    Some(match key {
        "space" | "k" => KeyIntent::TogglePause,
        "left" => KeyIntent::Skip(-SKIP_SECONDS),
        "right" => KeyIntent::Skip(SKIP_SECONDS),
        "up" => KeyIntent::Volume(VOLUME_STEP),
        "down" => KeyIntent::Volume(-VOLUME_STEP),
        "m" => KeyIntent::ToggleMute,
        "f" => KeyIntent::Fullscreen,
        "escape" => KeyIntent::Escape,
        _ => return None,
    })
}

/// Le volume après un pas du clavier : borné de 0 à 1, arrondi au pour cent (dix pas font 100 %).
pub(crate) fn stepped_volume(volume: f64, step: f64) -> f64 {
    ((volume + step).clamp(0.0, 1.0) * 100.0).round() / 100.0
}

/// Lecture demandée sur une bande-annonce arrivée au bout (mpv garde la dernière image, en pause) :
/// elle repart du début. À une demi-seconde de la fin, on est au bout.
pub(crate) fn replays_from_start(position: Option<f64>, duration: Option<f64>) -> bool {
    match (position, duration) {
        (Some(position), Some(duration)) if duration > 0.0 => position >= duration - 0.5,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shortcuts_of_a_trailer() {
        assert_eq!(key_intent("space"), Some(KeyIntent::TogglePause));
        assert_eq!(key_intent("k"), Some(KeyIntent::TogglePause));
        assert_eq!(key_intent("left"), Some(KeyIntent::Skip(-10.0)));
        assert_eq!(key_intent("right"), Some(KeyIntent::Skip(10.0)));
        assert_eq!(key_intent("up"), Some(KeyIntent::Volume(0.1)));
        assert_eq!(key_intent("down"), Some(KeyIntent::Volume(-0.1)));
        assert_eq!(key_intent("m"), Some(KeyIntent::ToggleMute));
        assert_eq!(key_intent("f"), Some(KeyIntent::Fullscreen));
        assert_eq!(key_intent("escape"), Some(KeyIntent::Escape));
        // Rien de ce qui n'a pas de sens : ni épisodes, ni incrustation.
        assert_eq!(key_intent("n"), None);
        assert_eq!(key_intent("p"), None);
        assert_eq!(key_intent("i"), None);
    }

    #[test]
    fn the_volume_steps_stay_within_bounds() {
        assert_eq!(stepped_volume(0.5, 0.1), 0.6);
        assert_eq!(stepped_volume(0.95, 0.1), 1.0);
        assert_eq!(stepped_volume(0.04, -0.1), 0.0);
        // Dix pas depuis le silence : 100 %, sans reste de virgule flottante.
        let mut volume = 0.0;
        for _ in 0..10 {
            volume = stepped_volume(volume, 0.1);
        }
        assert_eq!(volume, 1.0);
    }

    #[test]
    fn a_trailer_at_its_end_replays_from_the_start() {
        assert!(replays_from_start(Some(119.8), Some(120.0)));
        assert!(replays_from_start(Some(120.0), Some(120.0)));
        assert!(!replays_from_start(Some(60.0), Some(120.0)));
        assert!(!replays_from_start(None, Some(120.0)));
        assert!(!replays_from_start(Some(3.0), None));
    }
}
