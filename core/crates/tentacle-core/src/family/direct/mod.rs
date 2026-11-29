//! LA FAMILLE SANS SERVEUR TENTACLE — décision de Damien du 13/11 au soir,
//! carnet `docs/FAMILLE-DIRECT.md` (où vit chaque donnée, et la sécurité, noir
//! sur blanc).
//!
//! - `document` : la famille (chez le propriétaire) et le lien de chacun (chez lui) ;
//! - `remote` : lire et écrire un document AU NOM d'un compte précis de l'appareil ;
//! - `locate` : la famille du compte ouvert, et qui sur l'appareil peut l'écrire ;
//! - `cache` : la dernière composition vue (« Qui regarde ? » hors ligne, « Rejoindre ») ;
//! - `view` : ce que Réglages › Famille montre ; `sheet` : les gestes de la fiche de chaque profil ;
//! - `gestures` : fonder, rejoindre, quitter, retirer, régler un membre ;
//! - `guests`, `guest_account` : les invités (comptes Jellyfin cachés, administrateur requis).
//!
//! Mode DIRECT seulement : avec un serveur Tentacle, la Famille est la sienne
//! (`/api/family`) et ces intentions sont refusées (`accounts_direct_only`).

pub mod cache;
pub mod document;
#[cfg(test)]
pub(crate) mod fake_jellyfin;
mod gestures;
mod guest_account;
mod guest_pin;
mod guest_quick_connect;
mod guests;
mod handle;
mod locate;
mod mint;
mod remote;
pub mod sheet;
mod spread;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_guests;
#[cfg(test)]
mod tests_picker;
#[cfg(test)]
mod tests_sign_out;
#[cfg(test)]
mod tests_unverified;
mod view;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::accounts::direct::AccountRef;
use crate::family::contract::FamilyMemberRights;

pub use cache::{DIRECT_FAMILY_CACHE_KEY, FamilyCache, load_cache, read_cache};
pub use document::{FamilyDocument, FamilyLink, read_family, read_link};
pub use gestures::{REFUSAL_FAMILY_NO_TOKEN, REFUSAL_FAMILY_READ_ONLY};
pub use guest_account::{guest_policy, policy_holds};
pub use guest_quick_connect::REFUSAL_QUICK_CONNECT_OFF;
pub use guests::REFUSAL_GUESTS_NEED_ADMIN;
pub(crate) use handle::handle_direct_family;
pub use locate::FamilySource;
pub use mint::{REFUSAL_GUEST_NEEDS_ADMIN_HERE, mint_guest};
pub use view::{FamilyTile, FamilyView, GuestsBlock, JoinOffer};

/// Ce qu'un écran demande à la Famille sans serveur. L'acteur est TOUJOURS le
/// compte ouvert sur l'appareil.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum DirectFamilyIntent {
    /// La famille du compte ouvert, telle que Réglages › Famille la montre.
    DirectFamily,
    /// « Créer ma famille » : le compte ouvert en devient le propriétaire.
    DirectFamilyFound,
    /// Rejoindre la famille d'un propriétaire connecté sur cet appareil.
    DirectFamilyJoin { owner: AccountRef },
    /// Quitter sa famille (un membre).
    DirectFamilyLeave,
    /// Retirer un membre (le propriétaire).
    DirectFamilyRemoveMember { user_id: String },
    /// Régler un membre : parent, droit de créer des invités (le propriétaire).
    DirectFamilySetMember {
        user_id: String,
        #[serde(default)]
        parent: Option<bool>,
        #[serde(default)]
        rights: Option<FamilyMemberRights>,
    },
    /// Créer un invité (administrateur de Jellyfin). `lang` : la langue de son nom de compte.
    DirectFamilyCreateGuest {
        name: String,
        #[serde(default)]
        lang: Option<String>,
        /// Sa couleur (un nom de jeton du contrat) ; absente : celle de son identifiant.
        #[serde(default)]
        color: Option<String>,
    },
    /// Retirer un invité : son compte Jellyfin est supprimé.
    DirectFamilyRemoveGuest { user_id: String },
    /// Rendre un invité ouvrable sur CET appareil (son jeton s'y fabrique).
    DirectFamilyBringGuest { user_id: String },
    /// Poser (`next`) ou retirer le code PIN d'un invité qu'on gère.
    DirectFamilySetGuestPin {
        user_id: String,
        #[serde(default)]
        next: Option<String>,
    },
    /// Dissoudre la famille (le propriétaire).
    DirectFamilyDissolve,
}

/// Ce que rend chaque geste : la vue à jour — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum DirectFamilyAnswer {
    DirectFamily(Box<FamilyView>),
    DirectFamilyFound(Box<FamilyView>),
    DirectFamilyJoin(Box<FamilyView>),
    DirectFamilyLeave(Box<FamilyView>),
    DirectFamilyRemoveMember(Box<FamilyView>),
    DirectFamilySetMember(Box<FamilyView>),
    DirectFamilyCreateGuest(Box<FamilyView>),
    DirectFamilyRemoveGuest(Box<FamilyView>),
    DirectFamilyBringGuest(Box<FamilyView>),
    DirectFamilySetGuestPin(Box<FamilyView>),
    DirectFamilyDissolve(Box<FamilyView>),
}

impl DirectFamilyIntent {
    /// La variante de réponse de même `type`.
    pub fn answer(&self) -> fn(Box<FamilyView>) -> DirectFamilyAnswer {
        match self {
            Self::DirectFamily => DirectFamilyAnswer::DirectFamily,
            Self::DirectFamilyFound => DirectFamilyAnswer::DirectFamilyFound,
            Self::DirectFamilyJoin { .. } => DirectFamilyAnswer::DirectFamilyJoin,
            Self::DirectFamilyLeave => DirectFamilyAnswer::DirectFamilyLeave,
            Self::DirectFamilyRemoveMember { .. } => DirectFamilyAnswer::DirectFamilyRemoveMember,
            Self::DirectFamilySetMember { .. } => DirectFamilyAnswer::DirectFamilySetMember,
            Self::DirectFamilyCreateGuest { .. } => DirectFamilyAnswer::DirectFamilyCreateGuest,
            Self::DirectFamilyRemoveGuest { .. } => DirectFamilyAnswer::DirectFamilyRemoveGuest,
            Self::DirectFamilyBringGuest { .. } => DirectFamilyAnswer::DirectFamilyBringGuest,
            Self::DirectFamilySetGuestPin { .. } => DirectFamilyAnswer::DirectFamilySetGuestPin,
            Self::DirectFamilyDissolve => DirectFamilyAnswer::DirectFamilyDissolve,
        }
    }
}
