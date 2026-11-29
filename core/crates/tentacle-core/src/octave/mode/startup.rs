//! La règle du DÉMARRAGE — `octave/mode/octaveStartup.ts` : dans quel mode
//! l'application s'ouvre. Réglage d'APPAREIL (« Au démarrage, ouvrir »).
//!
//! `last` (défaut, et toute valeur inconnue) : le mode où l'on était en
//! quittant ; `octave` : toujours la musique ; `tentacle` : toujours les films
//! et séries. Octave indisponible : Tentacle, sans erreur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const OCTAVE_STARTUP_CHOICES: [&str; 3] = ["last", "octave", "tentacle"];

/// Une valeur lue sur le disque : ce qui n'est pas un choix connu vaut le défaut.
pub fn parse_octave_startup(raw: Option<&str>) -> &'static str {
    OCTAVE_STARTUP_CHOICES
        .into_iter()
        .find(|choice| Some(*choice) == raw)
        .unwrap_or("last")
}

/// Le mode VOULU au lancement, avant de savoir si Octave peut s'ouvrir.
pub fn startup_wants_octave(choice: &str, last_was_octave: bool) -> bool {
    match choice {
        "octave" => true,
        "tentacle" => false,
        _ => last_was_octave,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OctaveAvailabilityState {
    pub available: bool,
    /// L'absence est un fait (capacité absente, ou statut reçu).
    pub settled: bool,
}

/// Où arriver sur l'accueil : « pending » tant que la disponibilité n'est pas
/// connue (on ne peint RIEN), puis « octave » ou « tentacle ».
pub fn octave_landing(wants_octave: bool, availability: OctaveAvailabilityState) -> &'static str {
    if !wants_octave {
        "tentacle"
    } else if availability.available {
        "octave"
    } else if availability.settled {
        "tentacle"
    } else {
        "pending"
    }
}

/// Une page de TENTACLE (pas l'accueil) s'affiche, mode allumé : le mode s'éteint.
pub fn tentacle_page_ends_mode(on: bool, at_home: bool) -> bool {
    on && !at_home
}
