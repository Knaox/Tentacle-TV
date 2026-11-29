//! La Famille — le PROTOCOLE : les refus du serveur (un code par cas), le
//! temps réel et les notifications. Pendant de `familyProtocol.ts` (miroir du
//! backend) et de `familyLabels.ts` (lecture d'un refus côté client).
//!
//! ⚠️ Ces codes et ces noms traversent le réseau : ils ne se renomment jamais.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Chaque refus de la Famille et son statut HTTP, dans l'ordre du contrat.
/// `family.not_found` répond À L'IDENTIQUE à « n'existe pas » et « pas à vous ».
pub const FAMILY_ERROR_STATUS: [(&str, u16); 37] = [
    ("family.invalid_input", 400),
    ("family.pin_format", 400),
    ("family.candidate_invalid", 400),
    ("family.pairing_required", 401),
    ("family.disabled", 403),
    ("family.guests_disabled", 403),
    ("family.personal_session_required", 403),
    ("family.not_owner", 403),
    ("family.manage_locked", 403),
    ("family.manage_pin_required", 403),
    ("family.guest_account", 403),
    ("family.review_account", 403),
    ("family.guest_right_required", 403),
    ("family.owner_must_dissolve", 403),
    ("family.create_family_denied", 403),
    ("family.create_guests_denied", 403),
    ("family.guest_requests_denied", 403),
    ("family.pin_required", 403),
    ("family.pin_invalid", 403),
    ("family.not_found", 404),
    ("family.full", 409),
    ("family.guests_full", 409),
    ("family.already_member", 409),
    ("family.already_in_family", 409),
    ("family.invite_pending", 409),
    ("family.invite_closed", 409),
    ("family.enroll_required", 409),
    ("family.member_parental_refused", 409),
    ("family.profile_unavailable", 403),
    ("family.max_sessions", 403),
    ("family.invite_expired", 410),
    ("family.pin_locked", 423),
    ("family.invite_cooldown", 429),
    ("family.invite_quota", 429),
    ("family.guest_quota", 429),
    ("family.jellyfin_refused", 502),
    ("family.jellyfin_unavailable", 503),
];

/// Tous les codes, dans l'ordre du contrat.
pub fn family_error_codes() -> impl Iterator<Item = (&'static str, u16)> {
    FAMILY_ERROR_STATUS.into_iter()
}

/// Le code tel que le contrat le porte (durée `'static`), s'il existe.
pub fn known_family_error(code: &str) -> Option<&'static str> {
    family_error_codes()
        .map(|(known, _)| known)
        .find(|known| *known == code)
}

pub fn is_family_error_code(value: &Value) -> bool {
    value.as_str().is_some_and(|code| known_family_error(code).is_some())
}

/// Le statut HTTP d'un refus de la Famille.
pub fn family_error_status(code: &str) -> Option<u16> {
    family_error_codes()
        .find(|(known, _)| *known == code)
        .map(|(_, status)| status)
}

/// Le corps d'un refus de la Famille.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyErrorBody {
    pub code: String,
    pub message: String,
    /// `family.pin_invalid` : essais restants avant blocage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub attempts_left: Option<f64>,
    /// `family.pin_locked` : fin du blocage (ISO).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub locked_until: Option<String>,
    /// `family.invite_cooldown`, `family.invite_quota`, `family.guest_quota` : nouvel essai possible (ISO).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub retry_at: Option<String>,
    /// `family.invite_closed` : l'état de l'invitation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub status: Option<String>,
    /// `family.pairing_required` : le jumelage n'existe plus — la TV se déjumelle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub revoked: Option<bool>,
}

/// Le corps d'une réponse : l'objet lui-même, ou le TEXTE brut d'un corps JSON
/// (`JSON.parse`) ; rien si le texte n'est pas du JSON.
pub(crate) fn parsed_body(source: &Value) -> Option<Value> {
    match source {
        Value::String(text) => serde_json::from_str(text).ok(),
        other => Some(other.clone()),
    }
}

/// Le refus de la Famille contenu dans une réponse. Rien pour tout autre
/// échec : réseau coupé, serveur d'avant la Famille, autre route.
pub fn family_error_of(source: &Value) -> Option<FamilyErrorBody> {
    let body = parsed_body(source)?;
    let record = body.as_object()?;
    let code = record
        .get("code")
        .and_then(Value::as_str)
        .and_then(known_family_error)?;
    let text = |key: &str| record.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(FamilyErrorBody {
        code: code.to_owned(),
        message: text("message").unwrap_or_default(),
        attempts_left: record.get("attemptsLeft").and_then(Value::as_f64),
        locked_until: text("lockedUntil"),
        retry_at: text("retryAt"),
        status: text("status"),
        revoked: (record.get("revoked") == Some(&Value::Bool(true))).then_some(true),
    })
}

/// Ce champ du corps (objet, ou texte JSON) vaut-il exactement `true` ?
pub(crate) fn body_flag(source: &Value, key: &str) -> bool {
    parsed_body(source).is_some_and(|body| body.get(key) == Some(&Value::Bool(true)))
}

/// Un 401 qui met fin à une session de profil (et pas au jumelage).
pub fn is_profile_ended_reply(source: &Value) -> bool {
    body_flag(source, "profileEnded")
}

/// La clé i18n d'un refus : `family:errors.pin_invalid` pour `family.pin_invalid`.
pub fn family_error_key(code: &str) -> String {
    format!("family:errors.{}", code.strip_prefix("family.").unwrap_or(code))
}

/// Types de la cloche. Seule `family_invite` part aussi en push.
pub const FAMILY_NOTIFICATION_TYPES: [&str; 6] = [
    "family_invite",
    "family_invite_accepted",
    "family_invite_declined",
    "family_member_left",
    "family_member_removed",
    "family_dissolved",
];

pub fn is_family_notification_type(kind: &str) -> bool {
    FAMILY_NOTIFICATION_TYPES.contains(&kind)
}

/// La clé i18n du titre d'une notification de la Famille.
pub fn family_notification_key(kind: &str) -> String {
    format!("family:notifications.{kind}")
}

/// La préférence push de la Famille (`/api/push/preferences`), ACTIVÉE par défaut.
pub const FAMILY_PUSH_PREF_KEY: &str = "family";

/// Les portées de `family:update`. Tout client relit la Famille, quelle que soit la portée.
pub const FAMILY_UPDATE_SCOPES: [&str; 5] = ["family", "owned", "memberships", "invitations", "settings"];

/// Pourquoi une session de profil a cessé (`family:profile-ended`).
pub const FAMILY_PROFILE_END_REASONS: [&str; 12] = [
    "closed",
    "replaced",
    "removed",
    "left",
    "guest_deleted",
    "pin_changed",
    "dissolved",
    "families_disabled",
    "guests_disabled",
    "unpaired",
    "account_deleted",
    "family_changed",
];

/// Code de fermeture du socket d'une session de profil terminée.
pub const FAMILY_PROFILE_ENDED_CLOSE_CODE: u16 = 4010;
