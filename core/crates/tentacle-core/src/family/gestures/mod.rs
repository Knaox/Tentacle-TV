//! LES GESTES de la Famille, TYPÉS : un écran dit ce qu'il veut (« créer cet invité », « poser ce
//! code »), jamais le nom d'une route ni la forme d'un corps. Avec un serveur, chacun part à la route du
//! contrat ; en direct, à la famille gardée chez Jellyfin (`direct`). Le serveur juge tout ; son refus
//! revient par son code, et ses précisions (essais restants, heure) se relisent (`familyRefusal`).
//!
//! `send` : les envois, serveur ou direct ; `handle` : une intention, un geste.

mod handle;
mod refusal_text;
mod send;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::parental::GuestParentalControls;
use super::parental_age::ParentalRating;
use super::parental_libraries::ParentalLibraryOption;
use super::pin_setup::{PinSetupKey, PinSetupMove, PinSetupView};
use crate::accounts::direct::AccountRef;
use crate::text::said::Said;

pub use handle::handle_gesture;
pub(super) use send::{libraries_of, note_refusal, parental_options};

/// Décocher la dernière bibliothèque : un profil en garde au moins une.
pub const REFUSAL_LAST_LIBRARY: &str = "family_last_library";
/// Ce geste n'existe pas dans ce mode (sans serveur : ni âge, ni bibliothèques, ni « peut demander »).
pub const REFUSAL_NOT_HERE: &str = "family_not_here";

/// Une photo trop lourde pour un invité : le serveur la refuserait.
pub const REFUSAL_PHOTO_TOO_LARGE: &str = "family_photo_too_large";

/// Un droit simple d'un profil.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyRight {
    /// Un membre peut créer des invités.
    CreateGuests,
    /// Un invité peut demander des films.
    RequestTitles,
    /// Un membre est parent.
    Parent,
}

/// La réponse à une invitation reçue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyInvitationReply {
    Accept,
    Decline,
    /// « Plus tard » : l'affiche ne revient pas avant un moment.
    Later,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum FamilyGestureIntent {
    /// Les comptes du serveur qu'on peut inviter ; `query` : ce qui est cherché.
    FamilyCandidates {
        #[serde(default)]
        query: String,
    },
    FamilyInvite {
        user_id: String,
    },
    FamilyCancelInvite {
        id: String,
    },
    FamilyReply {
        id: String,
        reply: FamilyInvitationReply,
    },
    /// Quitter sa famille (un membre).
    FamilyLeave {
        #[serde(default)]
        family_id: Option<String>,
    },
    /// Dissoudre la famille (son propriétaire).
    FamilyDissolve,
    /// Sans serveur : fonder la sienne, ou rejoindre celle d'un propriétaire connecté ici.
    FamilyFound,
    FamilyJoin {
        owner: AccountRef,
    },
    /// Son code PIN : `next` absent, il se retire ; `current` est exigé dès qu'il y en a un.
    FamilySetOwnPin {
        #[serde(default)]
        next: Option<String>,
        #[serde(default)]
        current: Option<String>,
    },
    FamilySetGuestPin {
        user_id: String,
        #[serde(default)]
        next: Option<String>,
    },
    /// La gestion d'une séance de profil, rouverte par SON code.
    FamilyUnlock {
        pin: String,
    },
    FamilyCreateGuest {
        name: String,
        color: String,
        /// La langue du nom de compte (sans serveur).
        #[serde(default)]
        lang: Option<String>,
    },
    /// Retirer un membre, ou supprimer un invité et sa lecture.
    FamilyRemove {
        user_id: String,
        guest: bool,
    },
    FamilySetRight {
        user_id: String,
        right: FamilyRight,
        on: bool,
    },
    /// Ce que le contrôle parental peut régler ici.
    FamilyParentalOptions,
    /// Le contrôle parental entier ; `controls` absent : le retirer.
    FamilySetParental {
        user_id: String,
        guest: bool,
        #[serde(default)]
        controls: Option<GuestParentalControls>,
    },
    FamilyLibraries {
        user_id: String,
    },
    /// `allowed` absent : toutes, celles d'après comprises.
    FamilySetLibraries {
        user_id: String,
        #[serde(default)]
        allowed: Option<Vec<String>>,
    },
    /// Cocher ou décocher une bibliothèque : la liste se relit et se réécrit ici.
    FamilyToggleLibrary {
        user_id: String,
        library_id: String,
    },
    /// La photo d'un invité : base64 nu, et son type (`image/webp`…).
    FamilyGuestPhoto {
        user_id: String,
        image: String,
        content_type: String,
    },
    /// Les précisions du dernier refus : sa phrase, les essais restants, l'heure du prochain essai.
    FamilyRefusal,
    /// Le refus `code`, en phrases à dire à la suite.
    FamilyRefusalText {
        code: String,
        lang: String,
        #[serde(default)]
        tz_offset_minutes: i32,
    },
    /// Le pavé où se pose un code (`pin_setup`) ; `guest` : celui d'un invité.
    FamilyPinOpen {
        has_pin: bool,
        #[serde(default)]
        #[ts(optional = nullable)]
        guest: Option<String>,
    },
    FamilyPinPress {
        key: PinSetupKey,
    },
    FamilyPinClose,
}

/// Un compte qu'on peut inviter, ou pourquoi non.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyGuestlistEntry {
    pub user_id: String,
    pub name: String,
    pub photo_url: Option<String>,
    pub invitable: bool,
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub note_key: Option<crate::wire::FixedStr>,
}

/// Ce que le contrôle parental sait régler (la table de Jellyfin).
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct FamilyParentalChoices {
    pub parental_ratings: Vec<ParentalRating>,
    pub unrated_item_types: Vec<String>,
    pub known_tags: Vec<String>,
}

/// Les bibliothèques d'un profil : celles qu'on peut lui ouvrir, celles qu'il a (`null` : toutes).
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct FamilyProfileLibraries {
    pub available: Vec<ParentalLibraryOption>,
    pub allowed: Option<Vec<String>>,
}

/// Le dernier refus, en mots.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyRefusalWords {
    /// `family:errors.…` ; vide : aucun refus de la Famille.
    pub key: String,
    #[ts(type = "number | null")]
    pub attempts_left: Option<i64>,
    #[ts(type = "number | null")]
    pub until_ms: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyGestureAnswer {
    FamilyCandidates(Vec<FamilyGuestlistEntry>),
    FamilyInvite(()),
    FamilyCancelInvite(()),
    FamilyReply(()),
    FamilyLeave(()),
    FamilyDissolve(()),
    FamilyFound(()),
    FamilyJoin(()),
    FamilySetOwnPin(()),
    FamilySetGuestPin(()),
    FamilyUnlock(()),
    FamilyCreateGuest(()),
    FamilyRemove(()),
    FamilySetRight(()),
    FamilyParentalOptions(Box<FamilyParentalChoices>),
    FamilySetParental(()),
    FamilyLibraries(Box<FamilyProfileLibraries>),
    FamilySetLibraries(()),
    FamilyToggleLibrary(()),
    /// La nouvelle étiquette de la photo, si Jellyfin la dit déjà.
    FamilyGuestPhoto(Option<String>),
    FamilyRefusal(FamilyRefusalWords),
    FamilyRefusalText(Vec<Said>),
    FamilyPinOpen(PinSetupView),
    FamilyPinPress(PinSetupMove),
    FamilyPinClose(()),
}
