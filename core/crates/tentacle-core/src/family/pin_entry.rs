//! Le PAVÉ DU CODE PIN — quatre chiffres, à la télécommande comme au clavier.
//! Pendant de `familyPinEntry.ts`. Module pur, horloge injectée.
//!
//! Le client ne compare RIEN en mode serveur : le quatrième chiffre part au
//! serveur (`submit`), qui seul dit juste, faux ou bloqué ; le code ne vit que
//! le temps de cet appel, jamais sur le disque.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::iso_date::js_date_parse;
use super::limits::FAMILY_PIN_LENGTH;
use super::profile_refusal::ProfileRefusal;

/// Les touches, dans l'ordre du pavé : une rangée, comme le code de l'Apple TV.
pub const PIN_DIGITS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum PinPhase {
    /// On tape ; ⌫ efface le dernier chiffre.
    Typing,
    /// Le code est parti, le pavé ne prend plus rien.
    Checking,
    /// Refusé — les points se vident, le prochain chiffre recommence.
    Wrong,
    /// Trop d'essais, le pavé se tait jusqu'à `locked_until`.
    Locked,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PinEntry {
    pub digits: String,
    pub phase: PinPhase,
    /// Après un refus : les essais restants avant blocage.
    pub attempts_left: Option<f64>,
    /// Bloqué jusqu'à (ISO).
    pub locked_until: Option<String>,
}

/// Le pavé au départ.
pub fn pin_entry_start() -> PinEntry {
    PinEntry {
        digits: String::new(),
        phase: PinPhase::Typing,
        attempts_left: None,
        locked_until: None,
    }
}

/// Ce blocage court-il encore ? Une date vide ou illisible : non.
fn locked_after(until: Option<&str>, now: i64) -> bool {
    until
        .filter(|text| !text.is_empty())
        .and_then(js_date_parse)
        .is_some_and(|at| at > now)
}

/// Le pavé d'un profil : bloqué d'emblée si le serveur l'a dit.
pub fn pin_entry_for(locked_until: Option<&str>, now: i64) -> PinEntry {
    if locked_after(locked_until, now) {
        PinEntry {
            phase: PinPhase::Locked,
            locked_until: locked_until.map(str::to_owned),
            ..pin_entry_start()
        }
    } else {
        pin_entry_start()
    }
}

/// Ce que donne un chiffre : le pavé, et le code à envoyer s'il est complet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PinPress {
    pub entry: PinEntry,
    pub submit: Option<String>,
}

/// Un chiffre : le quatrième envoie le code (`submit`), une fois.
pub fn press_pin_digit(entry: &PinEntry, digit: &str) -> PinPress {
    if matches!(entry.phase, PinPhase::Checking | PinPhase::Locked) {
        return PinPress {
            entry: entry.clone(),
            submit: None,
        };
    }
    let before = if entry.phase == PinPhase::Wrong {
        ""
    } else {
        entry.digits.as_str()
    };
    let digits = format!("{before}{digit}");
    // `length` et `slice` de JavaScript comptent des unités UTF-16.
    let units: Vec<u16> = digits.encode_utf16().collect();
    if units.len() >= FAMILY_PIN_LENGTH {
        let code = String::from_utf16_lossy(&units[..FAMILY_PIN_LENGTH]);
        return PinPress {
            entry: PinEntry {
                digits: code.clone(),
                phase: PinPhase::Checking,
                ..entry.clone()
            },
            submit: Some(code),
        };
    }
    PinPress {
        entry: PinEntry {
            digits,
            phase: PinPhase::Typing,
            ..entry.clone()
        },
        submit: None,
    }
}

/// ⌫ : le dernier chiffre (après un refus, il n'y a plus rien à effacer).
pub fn erase_pin_digit(entry: &PinEntry) -> PinEntry {
    match entry.phase {
        PinPhase::Checking | PinPhase::Locked => entry.clone(),
        PinPhase::Wrong => PinEntry {
            digits: String::new(),
            phase: PinPhase::Typing,
            ..entry.clone()
        },
        PinPhase::Typing => {
            let mut units: Vec<u16> = entry.digits.encode_utf16().collect();
            units.pop();
            PinEntry {
                digits: String::from_utf16_lossy(&units),
                ..entry.clone()
            }
        }
    }
}

/// Le serveur a refusé le code. Tout autre refus vide le pavé : l'écran dit le reste.
pub fn pin_refused(entry: &PinEntry, refusal: &ProfileRefusal) -> PinEntry {
    let emptied = PinEntry {
        digits: String::new(),
        ..entry.clone()
    };
    match refusal {
        ProfileRefusal::PinInvalid { attempts_left } => PinEntry {
            phase: PinPhase::Wrong,
            attempts_left: Some(*attempts_left),
            ..emptied
        },
        ProfileRefusal::Locked { until } => PinEntry {
            phase: PinPhase::Locked,
            locked_until: until.clone(),
            ..emptied
        },
        _ => PinEntry {
            phase: PinPhase::Typing,
            ..emptied
        },
    }
}

/// Un blocage échu rouvre le pavé ; rien : rien ne change.
pub fn pin_lock_lapsed(entry: &PinEntry, now: i64) -> Option<PinEntry> {
    if entry.phase != PinPhase::Locked || locked_after(entry.locked_until.as_deref(), now) {
        return None;
    }
    Some(pin_entry_start())
}

/// Le temps avant la fin du blocage (ms), pour réveiller le pavé ; rien hors blocage.
pub fn pin_lock_remaining_ms(entry: &PinEntry, now: i64) -> Option<i64> {
    if entry.phase != PinPhase::Locked {
        return None;
    }
    let until = entry.locked_until.as_deref().filter(|text| !text.is_empty())?;
    js_date_parse(until).map(|at| (at - now).max(0))
}
