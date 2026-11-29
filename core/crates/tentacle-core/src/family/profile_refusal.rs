//! Ce qu'un client FAIT d'un refus du serveur de la Famille — sur « Qui
//! regarde ? », le pavé du PIN et « Gérer les profils ». Pendant de
//! `familyProfileRefusal.ts` : le serveur dit le code, cette règle dit l'écran.
//!
//! Seul un jumelage RÉVOQUÉ déjumelle ; une session de profil terminée ramène
//! à « Qui regarde ? ». Un serveur muet, saturé ou coupé ne conclut rien.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::protocol::{body_flag, family_error_of, is_profile_ended_reply};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ProfileRefusal {
    PinInvalid {
        attempts_left: f64,
    },
    PinRequired,
    Locked {
        until: Option<String>,
    },
    /// Le profil n'est plus ouvrable ici (retiré, supprimé) : relire la liste.
    Unavailable,
    /// L'administration a coupé les familles ou les invités : relire la liste.
    Disabled {
        code: String,
    },
    /// Le jumelage n'existe plus : se déjumeler.
    Unpaired,
    /// Un jeton d'avant les profils : l'échange d'abord.
    Enroll,
    /// « Gérer les profils » s'est refermé : le PIN, de nouveau.
    ManageLocked,
    /// La session de profil qui portait l'appel a cessé : « Qui regarde ? ».
    Ended,
    /// Un autre refus : le dire (`family:errors.<code>`), rien d'autre.
    Failed {
        code: Option<String>,
    },
    Offline,
}

/// `status` : le statut HTTP, 0 sans réponse ; `body` : le corps (objet, ou texte JSON).
pub fn profile_refusal_of(status: i64, body: &Value) -> ProfileRefusal {
    if status == 0 {
        return ProfileRefusal::Offline;
    }
    if let Some(error) = family_error_of(body) {
        return match error.code.as_str() {
            "family.pin_invalid" => ProfileRefusal::PinInvalid {
                attempts_left: error.attempts_left.unwrap_or(0.0).max(0.0),
            },
            "family.pin_required" => ProfileRefusal::PinRequired,
            "family.pin_locked" => ProfileRefusal::Locked {
                until: error.locked_until,
            },
            "family.profile_unavailable" | "family.not_found" => ProfileRefusal::Unavailable,
            "family.disabled" | "family.guests_disabled" => ProfileRefusal::Disabled { code: error.code },
            "family.pairing_required" if error.revoked == Some(true) => ProfileRefusal::Unpaired,
            "family.enroll_required" => ProfileRefusal::Enroll,
            "family.manage_locked" => ProfileRefusal::ManageLocked,
            "family.jellyfin_unavailable" => ProfileRefusal::Offline,
            _ => ProfileRefusal::Failed { code: Some(error.code) },
        };
    }
    if is_profile_ended_reply(body) {
        return ProfileRefusal::Ended;
    }
    if status == 401 && body_flag(body, "revoked") {
        return ProfileRefusal::Unpaired;
    }
    if status >= 500 || status == 429 || status == 408 {
        return ProfileRefusal::Offline;
    }
    ProfileRefusal::Failed { code: None }
}

/// Les refus qui obligent à relire « Qui regarde ? » (la liste a changé sous nos pieds).
pub fn refusal_reloads_profiles(refusal: &ProfileRefusal) -> bool {
    matches!(
        refusal,
        ProfileRefusal::Unavailable | ProfileRefusal::Disabled { .. } | ProfileRefusal::PinRequired
    )
}
