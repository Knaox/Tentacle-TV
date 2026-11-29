//! La Famille — ses LIMITES : les bornes et les délais que le serveur fait
//! respecter et que les clients montrent. Pendant exact de `familyLimits.ts`
//! (shared, recopié octet pour octet dans le backend) : aucune valeur ne bouge.

const HOUR_MS: i64 = 3_600_000;

/// Profils d'une famille, propriétaire compris (invitations en attente comptées).
pub const FAMILY_MAX_PROFILES: i64 = 6;
/// La limite de profils par famille que l'administration règle (capacité
/// `family.profilesLimit`) : de deux à `FAMILY_MAX_PROFILES`, qui reste le défaut.
pub const FAMILY_PROFILES_LIMIT_MIN: i64 = 2;
/// Invités d'une famille, au plus — tous créateurs confondus.
pub const FAMILY_MAX_GUESTS: i64 = 3;
/// Une invitation vaut sept jours.
pub const FAMILY_INVITATION_TTL_MS: i64 = 7 * 24 * HOUR_MS;
/// Après un refus, le même propriétaire ne réinvite pas ce compte avant sept jours.
pub const FAMILY_DECLINE_COOLDOWN_MS: i64 = 7 * 24 * HOUR_MS;
/// Invitations envoyées par un propriétaire sur 24 heures glissantes.
pub const FAMILY_INVITES_PER_DAY: usize = 10;
/// Invitations en attente pour un même destinataire, toutes familles confondues.
pub const FAMILY_MAX_PENDING_PER_INVITEE: i64 = 10;
/// Invités créés dans une famille sur 24 heures glissantes, tous créateurs confondus.
pub const FAMILY_GUESTS_PER_DAY: usize = 6;
/// « Plus tard » : l'affiche ne revient pas avant ce délai.
pub const FAMILY_SNOOZE_MS: i64 = 24 * HOUR_MS;
/// Le code PIN : exactement quatre chiffres.
pub const FAMILY_PIN_LENGTH: usize = 4;
/// Essais ratés avant blocage, par profil.
pub const FAMILY_PIN_MAX_FAILURES: i64 = 5;
/// Durées des blocages successifs (le dernier se répète) ; une réussite remet à zéro.
pub const FAMILY_PIN_LOCK_STEPS_MS: [i64; 4] = [15 * 60_000, HOUR_MS, 4 * HOUR_MS, 24 * HOUR_MS];
/// « Gérer les profils » : ouvert par le PIN de qui gère, pour dix minutes.
pub const FAMILY_MANAGE_UNLOCK_MS: i64 = 10 * 60_000;
/// Le nom d'un invité, une fois nettoyé.
pub const FAMILY_GUEST_NAME_MAX: usize = 20;
/// « Qui regarde ? » s'affiche dès deux profils.
pub const FAMILY_PICKER_MIN_PROFILES: i64 = 2;
/// La photo d'un invité : l'image envoyée en base64, au plus.
pub const FAMILY_GUEST_PHOTO_MAX_BASE64: usize = 1_500_000;
/// Les formats que le serveur relaie à Jellyfin pour la photo d'un invité.
pub const FAMILY_GUEST_PHOTO_TYPES: [&str; 3] = ["image/jpeg", "image/png", "image/webp"];

/// Vingt-quatre heures, la fenêtre glissante des quotas.
pub(crate) const DAY_MS: i64 = 24 * HOUR_MS;
