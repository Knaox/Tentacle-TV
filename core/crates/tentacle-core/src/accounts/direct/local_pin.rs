//! Le code PIN LOCAL — mode direct. Il verrouille CET APPAREIL, pas le
//! compte : Jellyfin n'en sait rien, et le même compte s'ouvre sans lui sur un
//! autre appareil. Quatre chiffres, les mêmes essais et les mêmes blocages
//! que le PIN de la Famille (`family::rules` : cinq essais, blocages
//! croissants) — mais comptés sur l'appareil, puisqu'aucun serveur ne compte.
//!
//! Les refus sont ceux du serveur de la Famille (`ProfileRefusal`) : le pavé
//! du code (`family::pin_entry`) est le MÊME dans les deux modes.
//!
//! Le code n'est jamais gardé en clair : seule son empreinte salée l'est
//! (`PinHasher`, donné par qui héberge le cœur).

use super::model::{AccountRef, AccountStay, DeviceAccount, DeviceAccounts, LocalPin};
use crate::family::iso_date::js_to_iso_string;
use crate::family::profile_refusal::ProfileRefusal;
use crate::family::rules::{after_pin_failure, is_valid_pin_text, pin_gate};

/// L'empreinte d'un code PIN. Le cœur n'a pas de cryptographie à lui : elle
/// lui est donnée (dépendance demandée à l'axe du socle — voir le rapport).
pub trait PinHasher {
    /// L'empreinte salée d'un code, au format de celles du serveur
    /// (`scrypt$N$r$p$sel$empreinte`). Jamais le code lui-même.
    fn seal(&self, pin: &str) -> String;
    /// Ce code est-il celui de cette empreinte ? Comparaison à temps constant.
    fn matches(&self, pin: &str, verifier: &str) -> bool;
}

fn pin_format() -> ProfileRefusal {
    ProfileRefusal::Failed {
        code: Some("family.pin_format".to_owned()),
    }
}

/// Le code présenté pour ce compte — la règle du serveur (`checkProfilePin`),
/// dans le même ordre : sans code posé, rien à vérifier ; bloqué ; code
/// absent ; code mal formé (ne coûte pas un essai) ; juste (les essais ratés
/// s'effacent) ; faux (un essai de plus, et peut-être un blocage).
///
/// ⚠️ Un refus CHANGE le compte (ses essais) : le document se garde aussi
/// après un refus.
pub fn check_local_pin(
    account: &mut DeviceAccount,
    pin: Option<&str>,
    hasher: &dyn PinHasher,
    now: i64,
) -> Result<(), ProfileRefusal> {
    let Some(local) = account.pin.as_mut() else {
        return Ok(());
    };
    let gate = pin_gate(local.attempts.as_ref(), now);
    if let Some(until) = gate.until.filter(|_| gate.locked) {
        return Err(ProfileRefusal::Locked {
            until: js_to_iso_string(until),
        });
    }
    let Some(pin) = pin.filter(|pin| !pin.is_empty()) else {
        return Err(ProfileRefusal::PinRequired);
    };
    if !is_valid_pin_text(pin) {
        return Err(pin_format());
    }
    if hasher.matches(pin, &local.verifier) {
        local.attempts = None;
        return Ok(());
    }
    let failure = after_pin_failure(local.attempts.as_ref(), now);
    local.attempts = Some(failure.state);
    Err(match failure.locked_until {
        Some(until) => ProfileRefusal::Locked {
            until: js_to_iso_string(until),
        },
        // Un compte d'essais se dit en nombre JSON, comme le serveur le rend.
        #[allow(clippy::cast_precision_loss)]
        None => ProfileRefusal::PinInvalid {
            attempts_left: failure.attempts_left as f64,
        },
    })
}

/// Ce que donne « poser, changer ou retirer son code » : le document suivant
/// (à garder même après un refus), puis le compte a-t-il un code, ou le refus.
pub struct LocalPinChange {
    pub accounts: DeviceAccounts,
    pub outcome: Result<bool, ProfileRefusal>,
}

/// Pose, change ou retire (`next` absent) le code PIN local d'un compte — la
/// règle de `changeOwnPin` : le nouveau doit être bien formé AVANT tout essai
/// (une faute de frappe ne coûte pas un essai), puis le code ACTUEL est exigé
/// dès qu'il y en a un, vérifié comme à l'ouverture (même compteur, même
/// blocage). Le compte que l'appareil retenait est oublié si son code change
/// d'état (posé ou retiré).
pub fn set_local_pin(
    mut accounts: DeviceAccounts,
    account: &AccountRef,
    next: Option<&str>,
    current: Option<&str>,
    hasher: &dyn PinHasher,
    now: i64,
) -> LocalPinChange {
    let key = account.key();
    let Some(known) = accounts.find_mut(account) else {
        return LocalPinChange {
            accounts,
            outcome: Err(ProfileRefusal::Unavailable),
        };
    };
    if next.is_some_and(|pin| !is_valid_pin_text(pin)) {
        return LocalPinChange {
            accounts,
            outcome: Err(pin_format()),
        };
    }
    if let Err(refusal) = check_local_pin(known, current, hasher, now) {
        return LocalPinChange {
            accounts,
            outcome: Err(refusal),
        };
    }
    known.pin = next.map(|pin| LocalPin {
        verifier: hasher.seal(pin),
        attempts: None,
    });
    known.pin_set_at = Some(now);
    let has_pin = known.pin.is_some();
    let stale = |stay: &AccountStay| stay.account.key() == key && stay.has_pin != has_pin;
    if accounts.stay.as_ref().is_some_and(stale) {
        accounts.stay = None;
    }
    LocalPinChange {
        accounts,
        outcome: Ok(has_pin),
    }
}
