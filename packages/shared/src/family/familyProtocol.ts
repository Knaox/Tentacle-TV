/**
 * La Famille — le PROTOCOLE : les refus du serveur (un code par cas), le
 * temps réel et les notifications. Données et corps : `familyContract.ts`.
 *
 * MIROIR : `apps/backend/src/family/familyProtocol.ts`, octet pour octet (voir
 * l'en-tête de `familyContract.ts`).
 */

// ── Erreurs ─────────────────────────────────────────────────────────────────

/** Chaque refus porte un code (et un message français, pour les journaux) :
 *  le client traduit le CODE (`family:errors.<code sans préfixe>`).
 *  `family.not_found` répond À L'IDENTIQUE à « n'existe pas » et « pas à
 *  vous » : rien ne confirme l'existence d'une invitation, d'un membre ou d'un
 *  invité d'autrui. Un membre qui tente un geste de propriétaire sur SA
 *  famille — ou vise un invité qu'il n'a pas créé — reçoit `family.not_owner`
 *  (403).
 *
 *  v2 : `family.already_in_family` (une famille par compte : la cible d'une
 *  invitation, ou le compte qui accepte, en a déjà une) ;
 *  `family.guest_right_required` (un membre sans le droit de créer des
 *  invités) ; `family.owner_must_dissolve` (le propriétaire ne quitte pas sa
 *  famille : il la dissout).
 *
 *  1.30.0 : `family.create_family_denied` / `family.create_guests_denied`
 *  (l'administration ne permet pas à ce compte de fonder une famille / de
 *  créer des profils invités — `familyRoles.ts`) ; `family.member_parental_refused`
 *  (un contrôle parental sur le propriétaire, un parent ou un administrateur
 *  Jellyfin ; ou nommer parent un membre qui en a un) ; `family.manage_pin_required`
 *  (gérer depuis une session de profil exige que ce profil ait un code PIN —
 *  `familyCallers.ts`, `profileManage`) ; `family.guest_requests_denied` (cocher
 *  « peut demander » sur un invité sans le droit `grantGuestRequests`, ou l'interrupteur
 *  de l'administration coupé — `familyRoles.ts`).
 *
 *  1.50.0 (`family.adminFamilies`) : aucun code nouveau — les familles composées par
 *  l'administration refusent avec ceux d'avant (`family.already_in_family`, `family.already_member`,
 *  `family.candidate_invalid`, `family.full`, `family.disabled`, `family.not_found`,
 *  `family.member_parental_refused`), et y joignent `userId` quand un compte est en cause. */
export const FAMILY_ERROR_STATUS = {
  "family.invalid_input": 400,
  "family.pin_format": 400,
  "family.candidate_invalid": 400,
  "family.pairing_required": 401,
  "family.disabled": 403,
  "family.guests_disabled": 403,
  "family.personal_session_required": 403,
  "family.not_owner": 403,
  "family.manage_locked": 403,
  "family.manage_pin_required": 403,
  "family.guest_account": 403,
  "family.review_account": 403,
  "family.guest_right_required": 403,
  "family.owner_must_dissolve": 403,
  "family.create_family_denied": 403,
  "family.create_guests_denied": 403,
  "family.guest_requests_denied": 403,
  "family.pin_required": 403,
  "family.pin_invalid": 403,
  "family.not_found": 404,
  "family.full": 409,
  "family.guests_full": 409,
  "family.already_member": 409,
  "family.already_in_family": 409,
  "family.invite_pending": 409,
  "family.invite_closed": 409,
  "family.enroll_required": 409,
  "family.member_parental_refused": 409,
  "family.profile_unavailable": 403,
  /** Le compte du profil a déjà `MaxActiveSessions` sessions chez Jellyfin (docs/DROITS-UTILISATEURS.md § 9.1). */
  "family.max_sessions": 403,
  "family.invite_expired": 410,
  "family.pin_locked": 423,
  "family.invite_cooldown": 429,
  "family.invite_quota": 429,
  "family.guest_quota": 429,
  "family.jellyfin_refused": 502,
  "family.jellyfin_unavailable": 503,
} as const;

export type FamilyErrorCode = keyof typeof FAMILY_ERROR_STATUS;

export interface FamilyErrorBody {
  code: FamilyErrorCode;
  message: string;
  /** `family.pin_invalid` : essais restants avant blocage. */
  attemptsLeft?: number;
  /** `family.pin_locked` : fin du blocage (ISO). */
  lockedUntil?: string;
  /** `family.invite_cooldown`, `family.invite_quota`, `family.guest_quota` : nouvel essai possible (ISO). */
  retryAt?: string;
  /** `family.invite_closed` : l'état de l'invitation. */
  status?: FamilyInvitationStatus;
  /** `family.pairing_required` : le jumelage n'existe plus — la TV se déjumelle. */
  revoked?: true;
  /** Les routes de l'administration seulement (1.50.0, `family.adminFamilies`) : le compte qui
   *  fait refuser le geste — `family.already_in_family`, `family.already_member`,
   *  `family.candidate_invalid`. Jamais rendu ailleurs (SEC-F-22 : un refus ne dit pas lequel). */
  userId?: string;
}

export type FamilyInvitationStatus = "pending" | "accepted" | "declined" | "cancelled" | "expired";

// ── Temps réel ──────────────────────────────────────────────────────────────

/** `family` : la famille de ce compte (v2 — partagée : propriétaire et membres
 *  relisent ensemble) ; `invitations` : les invitations reçues (l'affiche se
 *  montre en direct). `owned` et `memberships` : v1, encore émis tant que des
 *  clients les attendent. `settings` (1.31.1) : l'administration a changé ce que les comptes
 *  peuvent faire (interrupteurs, droits de création par défaut) — envoyé à TOUS les comptes
 *  connectés, qui relisent aussi la configuration (`features.family`). Tout client relit la
 *  Famille, quelle que soit la portée. */
export type FamilyUpdateScope = "family" | "owned" | "memberships" | "invitations" | "settings";

/** Pourquoi une session de profil a cessé (poussé sur ses sockets, puis fermeture 4010). */
export type FamilyProfileEndReason =
  | "closed"
  | "replaced"
  | "removed"
  | "left"
  | "guest_deleted"
  | "pin_changed"
  | "dissolved"
  | "families_disabled"
  | "guests_disabled"
  | "unpaired"
  | "account_deleted"
  /** La famille a changé sous la session (fusion à la migration v2, profil
   *  qui n'appartient plus à la famille de la TV). */
  | "family_changed";

export type FamilyWsMessage =
  | { type: "family:update"; scope: FamilyUpdateScope }
  | { type: "family:profile-ended"; reason: FamilyProfileEndReason };

/** Code de fermeture du socket d'une session de profil terminée. */
export const FAMILY_PROFILE_ENDED_CLOSE_CODE = 4010;

/** Ce que répond une porte (REST, proxy, rafraîchissement, socket) au jeton
 *  d'une session de profil TERMINÉE : la TV revient à « Qui regarde ? » — elle
 *  ne se déjumelle PAS (seul son jeton de jumelage révoqué l'y autorise :
 *  `family.pairing_required` + `revoked`). */
export interface FamilyProfileEndedReply {
  message: string;
  revoked: true;
  profileEnded: true;
}

// ── Notifications ───────────────────────────────────────────────────────────

/** Types de la cloche. La ligne garde des DONNÉES, jamais une phrase :
 *  `title` = le nom de l'autre (le propriétaire pour `family_invite`,
 *  `family_member_removed` et `family_dissolved` ; l'invité ou le membre
 *  sinon) ; `refId` = l'invitation (`family_invite*`) ou la famille. Seule
 *  `family_invite` part aussi en push (préférence `family`). */
export const FAMILY_NOTIFICATION_TYPES = [
  "family_invite",
  "family_invite_accepted",
  "family_invite_declined",
  "family_member_left",
  "family_member_removed",
  "family_dissolved",
] as const;
export type FamilyNotificationType = (typeof FAMILY_NOTIFICATION_TYPES)[number];

/** La préférence push de la Famille (`/api/push/preferences`), ACTIVÉE par défaut. */
export const FAMILY_PUSH_PREF_KEY = "family";
