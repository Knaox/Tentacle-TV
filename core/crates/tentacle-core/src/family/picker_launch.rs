//! « Qui regarde ? » côté client — ce que l'écran décide de MONTRER d'après
//! la réponse du serveur. Pendant de `familyPickerClient.ts`. Rien n'y est
//! décidé à la place du serveur : le PIN, les profils permis et la session
//! viennent de lui.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::iso_date::js_date_parse;
use super::picker::{PickerListing, PickerProfileState, PickerStay, stay_overrides_picker};
use super::rules::same_user_id;

/// « Qui regarde ? » au lancement : la règle de CET appareil (`atLaunch`), et
/// au moins deux profils — sinon il est sans objet.
pub fn show_picker_at_launch(listing: &PickerListing) -> bool {
    listing.at_launch == Some(true) && listing.picker_required == Some(true)
}

/// Le profil du compte lui-même (la session personnelle).
pub fn personal_picker_profile(listing: &PickerListing) -> Option<&PickerProfileState> {
    listing.profiles.iter().find(|profile| profile.personal == Some(true))
}

/// Le profil en cours sur cet appareil d'après le serveur.
pub fn current_picker_profile(listing: &PickerListing) -> Option<&PickerProfileState> {
    let current = listing.current_profile_id.as_deref()?;
    listing.profiles.iter().find(|profile| profile.user_id == current)
}

/// Ce profil est-il bloqué (trop d'essais de PIN) à cet instant ?
pub fn is_picker_profile_locked(locked_until: Option<&str>, now: i64) -> bool {
    locked_until.and_then(js_date_parse).is_some_and(|at| at > now)
}

/// Au lancement : `picker` (« Qui regarde ? »), `resume` (la session de profil
/// gardée par l'application), ou `personal` (la session du compte).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum PickerLaunch {
    Picker,
    Resume,
    Personal,
}

/// Le profil dont l'application garde le jeton de session.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HeldProfile {
    pub profile_id: String,
}

/// Au lancement, que montrer : « Qui regarde ? » si la règle de l'appareil le
/// demande (sauf le profil retenu, pour lui seul), ou si le serveur dit
/// l'appareil dans une session de profil dont l'application n'a plus le jeton
/// — revenir au compte sans son PIN serait un contournement.
pub fn picker_launch(
    listing: &PickerListing,
    held: Option<&HeldProfile>,
    stay: Option<&PickerStay>,
    now: i64,
) -> PickerLaunch {
    if show_picker_at_launch(listing) && !stay_overrides_picker(listing, stay, now) {
        return PickerLaunch::Picker;
    }
    let account = listing.account.as_ref().map(|account| account.user_id.as_str());
    if listing.current_profile_id.as_deref() == account {
        return PickerLaunch::Personal;
    }
    let resumes = held.is_some_and(|held| Some(held.profile_id.as_str()) == listing.current_profile_id.as_deref());
    if resumes {
        PickerLaunch::Resume
    } else {
        PickerLaunch::Picker
    }
}

/// Le cadenas FERMÉ d'une tuile de « Qui regarde ? » : seulement si la choisir
/// demandera VRAIMENT le code. `opens_without_pin` : les profils que cet écran
/// ouvre sans le pavé. AFFICHAGE seul : le serveur reste maître du PIN.
pub fn picker_shows_pin_lock(user_id: &str, has_pin: bool, opens_without_pin: &[Option<String>]) -> bool {
    has_pin && !opens_without_pin.iter().flatten().any(|id| same_user_id(id, user_id))
}
