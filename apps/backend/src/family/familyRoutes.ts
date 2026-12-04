/**
 * La Famille — les ROUTES et qui peut les appeler. Une seule table : le
 * serveur en tire ses chemins et sa garde d'appelant (aucun chemin écrit deux
 * fois), les clients leurs URL, la sécurité ses tests d'attaque.
 *
 * MIROIR : `apps/backend/src/family/familyRoutes.ts`, octet pour octet (voir
 * l'en-tête de `familyContract.ts`).
 *
 * Les appelants (`FamilyCaller`) et la règle qui ouvre la gestion à une
 * session de profil : `familyCallers.ts`. Une session de profil du BUREAU
 * (`familyPickerContract.ts`) n'est que `desktopProfile` — ouvrir la gestion —
 * ou, une fois celle-ci ouverte par SON code, `ownerProfile` / `memberProfile`.
 * « Qui regarde ? » s'y joue par la session personnelle de l'appareil
 * (`picker*`).
 *
 * L'acteur se déduit TOUJOURS du jeton, jamais d'un identifiant du corps ou
 * de la query. Aucune route ne prend d'identifiant de famille pour AGIR :
 * elles visent LA famille du porteur (il n'en a qu'une, propriétaire ou
 * membre). Le rôle se juge dans le service : un membre sur un geste de
 * propriétaire reçoit `family.not_owner`. Depuis un profil, chacun gère avec
 * les droits de SON rôle (`memberProfile`), jamais plus.
 *
 * Deux routes existantes changent de sens pour la TV (docs/FAMILLE.md) :
 * `POST /api/pair/self/revoke` porté par le jeton de jumelage DÉJUMELLE la TV
 * (ses sessions de profil avec) ; porté par un jeton de session de profil, il
 * ne ferme QUE cette session (« Changer de profil »).
 */

import type { FamilyCaller } from "./familyCallers";

export type FamilyHttpMethod = "GET" | "POST" | "PUT" | "DELETE";

export interface FamilyRouteSpec {
  method: FamilyHttpMethod;
  /** Chemin complet ; les paramètres en `:nom`. */
  path: string;
  callers: readonly FamilyCaller[];
  /** Borne par adresse IP ; absente : la borne générale du serveur. */
  rateLimit?: { max: number; windowMs: number };
}

const MINUTE = 60_000;
const HOUR = 3_600_000;

export const FAMILY_ROUTES = {
  /** → `FamilyOverviewDto`. */
  overview: { method: "GET", path: "/api/family", callers: ["personal", "ownerProfile", "memberProfile"] },
  /** `DissolveBody` → `{ dissolved: true }`. Le propriétaire seul : membres
   *  sortis, invités supprimés de Jellyfin (tous, quel que soit leur créateur). */
  dissolve: { method: "DELETE", path: "/api/family", callers: ["personal"], rateLimit: { max: 5, windowMs: HOUR } },
  /** `SetOwnPinBody` → `{ hasPin }`. Le PIN de CE compte, par lui-même : en
   *  session personnelle, ou depuis SA session de profil sur une TV — le
   *  propriétaire, un membre, un compte sans famille ; jamais un invité (son
   *  PIN est celui que pose son propriétaire ou son créateur :
   *  `family.guest_account`), jamais le compte de démonstration. `currentPin`
   *  exigé dès qu'un PIN existe. Ses AUTRES sessions de profil tombent sur
   *  toutes les TV, et son « Ne plus proposer à l'ouverture » ailleurs ; la
   *  session de TV qui agit reste, avec le sien. */
  setOwnPin: {
    method: "PUT",
    path: "/api/family/pin",
    callers: ["personal", "tvProfile"],
    rateLimit: { max: 10, windowMs: MINUTE },
  },
  /** `CreateGuestBody` → `FamilyProfileDto`. Le propriétaire, ou un membre qui
   *  en a le droit (`family.guest_right_required` sinon) : l'invité entre dans
   *  la famille PARTAGÉE, `createdBy` = son créateur. Un compte sans famille
   *  crée la sienne au passage ; un membre, jamais. */
  createGuest: {
    method: "POST",
    path: "/api/family/guests",
    callers: ["personal", "ownerProfile", "memberProfile"],
    rateLimit: { max: 10, windowMs: HOUR },
  },
  /** → `{ deleted: true }`. Le propriétaire : tout invité ; un membre : ceux
   *  qu'il a créés (`family.not_owner` sinon). Son compte Jellyfin est
   *  supprimé (sa lecture est perdue). */
  deleteGuest: { method: "DELETE", path: "/api/family/guests/:userId", callers: ["personal", "ownerProfile", "memberProfile"] },
  /** `SetGuestRightsBody` → `FamilyGuestRights`. Le propriétaire (et, 1.30.0, un parent) règle les
   *  droits d'un invité — « peut demander » : l'invité utilise les
   *  extensions à SON PROPRE NOM, personne n'agit pour un autre. */
  setGuestRights: {
    method: "PUT",
    path: "/api/family/guests/:userId/rights",
    callers: ["personal", "ownerProfile", "memberProfile"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** `SetPinBody` → `{ hasPin }`. Le PIN d'un invité : le propriétaire (et un
   *  parent), ou le membre qui l'a créé — depuis un profil aussi (1.30.0). */
  setGuestPin: {
    method: "PUT",
    path: "/api/family/guests/:userId/pin",
    callers: ["personal", "ownerProfile", "memberProfile"],
    rateLimit: { max: 10, windowMs: MINUTE },
  },
  /** `SetGuestPhotoBody` → `GuestPhotoDto`. La photo d'un invité (1.30.0) : mêmes droits que son
   *  PIN. Relayée à Jellyfin avec la clé du serveur (l'invité n'a pas de mot de passe). */
  setGuestPhoto: {
    method: "PUT",
    path: "/api/family/guests/:userId/photo",
    callers: ["personal", "ownerProfile", "memberProfile"],
    rateLimit: { max: 20, windowMs: MINUTE },
  },
  /** `SetGuestParentalBody` → `GuestParentalDto`. Le contrôle parental d'un invité
   *  (1.30.0) : le propriétaire (et un parent) pour tout invité, le membre pour ceux qu'il a créés.
   *  L'invité reçoit l'intersection avec les restrictions de son créateur. Rend
   *  `GuestParentalDto` (`{ parental, parentalCeiling }`). */
  setGuestParental: {
    method: "PUT",
    path: "/api/family/guests/:userId/parental",
    callers: ["personal", "ownerProfile", "memberProfile"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** → `FamilyParentalOptionsDto` (1.30.0) : la table des notes de Jellyfin, les types
   *  non classés, les étiquettes connues. Réservée à qui peut régler au moins un
   *  invité (le propriétaire, ou un membre qui en a créé) — `family.not_owner` sinon. */
  parentalOptions: { method: "GET", path: "/api/family/parental/options", callers: ["personal", "ownerProfile", "memberProfile"] },
  /** → `{ removed: true }`. Le membre sort ; son compte Jellyfin n'est jamais touché. */
  removeMember: { method: "DELETE", path: "/api/family/members/:userId", callers: ["personal", "ownerProfile"] },
  /** `SetMemberRightsBody` → `FamilyMemberRights`. Le propriétaire règle les
   *  droits d'un membre (v2). Retirer un droit ne supprime rien. */
  setMemberRights: {
    method: "PUT",
    path: "/api/family/members/:userId/rights",
    callers: ["personal", "ownerProfile"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** `SetMemberRoleBody` → `MemberRoleDto` (1.30.0, `family.roles`). Le propriétaire SEUL nomme un
   *  membre parent ou le lui retire ; jamais un membre sous contrôle parental (`member_parental_refused`). */
  setMemberRole: {
    method: "PUT",
    path: "/api/family/members/:userId/role",
    callers: ["personal", "ownerProfile"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** `SetMemberParentalBody` → `GuestParentalDto` (1.30.0, `family.memberParental`). Le contrôle parental
   *  d'un MEMBRE mineur, par le propriétaire ou un parent — jamais sur le propriétaire, un parent ni un
   *  administrateur Jellyfin. Écrit dans SA politique (base ∩ voulu) ; aucun réglage = retiré, base rendue. */
  setMemberParental: {
    method: "PUT",
    path: "/api/family/members/:userId/parental",
    callers: ["personal", "ownerProfile", "memberProfile"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** → `FamilyLibrariesDto` (1.30.0, `family.libraryLimits`). Les bibliothèques qu'un invité ou un
   *  membre mineur verrait sans la famille, et celles qu'elle lui permet — à qui règle son contrôle
   *  parental seulement (`family.not_owner`, `family.member_parental_refused` sinon). Lu à la demande. */
  profileLibraries: {
    method: "GET",
    path: "/api/family/profiles/:userId/libraries",
    callers: ["personal", "ownerProfile", "memberProfile"],
    rateLimit: { max: 60, windowMs: MINUTE },
  },
  /** `SetFamilyLibrariesBody` → `FamilyLibrariesDto` (1.30.0, `family.libraryLimits`). La liste ENTIÈRE
   *  des bibliothèques permises (null : toutes celles du plafond), écrite dans SA politique Jellyfin
   *  (plafond ∩ voulu) ; mêmes droits que son contrôle parental. Un membre qui part retrouve les siennes. */
  setProfileLibraries: {
    method: "PUT",
    path: "/api/family/profiles/:userId/libraries",
    callers: ["personal", "ownerProfile", "memberProfile"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** → `PromptsResetDto` (1.30.0, `family.promptsReset`). « Reproposer le code PIN et la photo » :
   *  le premier passage de CE profil reviendra à sa prochaine ouverture, sur n'importe quelle TV
   *  et sur le bureau, si le code ou la photo manquent toujours. Mêmes droits que son code ou sa
   *  photo (`canResetPrompts`) : soi-même, le propriétaire, un parent pour les invités et les
   *  membres mineurs, le créateur d'un invité. */
  resetPrompts: {
    method: "POST",
    path: "/api/family/profiles/:userId/prompts/reset",
    callers: ["personal", "ownerProfile", "memberProfile"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** `?q=` → `FamilyCandidateDto[]`. v2 : TOUS les comptes du serveur, cachés
   *  de l'écran de connexion compris, affinés par la saisie ; jamais un invité,
   *  un compte désactivé ni soi-même. Déjà dans une famille : `in_family`,
   *  pas invitable. Le propriétaire (ou un compte sans famille) seulement. */
  candidates: {
    method: "GET",
    path: "/api/family/candidates",
    callers: ["personal", "ownerProfile"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** `InviteBody` → `OutgoingInvitationDto`. Le propriétaire seul — un compte
   *  sans famille crée la sienne au passage, un membre jamais
   *  (`family.not_owner`). La cible n'est dans aucune famille
   *  (`family.already_in_family`). */
  invite: {
    method: "POST",
    path: "/api/family/invitations",
    callers: ["personal", "ownerProfile"],
    rateLimit: { max: 20, windowMs: HOUR },
  },
  // Les gestes sur une invitation portent son identifiant dans le CORPS
  // (`InvitationActionBody`) : le serveur journalise ses URL.
  /** → `{ cancelled: true }`. Le propriétaire retire une invitation en attente. */
  cancelInvite: { method: "POST", path: "/api/family/invitations/cancel", callers: ["personal", "ownerProfile"] },
  /** → `FamilyMembershipDto`. Le destinataire, en session personnelle, s'il
   *  n'est dans aucune famille (`family.already_in_family`) ; ses autres
   *  invitations en attente sont closes. */
  acceptInvite: { method: "POST", path: "/api/family/invitations/accept", callers: ["personal"] },
  /** → `{ declined: true }`. */
  declineInvite: { method: "POST", path: "/api/family/invitations/decline", callers: ["personal"] },
  /** → `IncomingInvitationDto`. « Plus tard » : l'affiche se tait, la cloche garde. */
  snoozeInvite: { method: "POST", path: "/api/family/invitations/snooze", callers: ["personal"] },
  /** → `{ left: true }`. Un membre quitte SA famille ; le propriétaire ne la
   *  quitte pas, il la dissout (`family.owner_must_dissolve`). */
  leave: { method: "POST", path: "/api/family/memberships/:familyId/leave", callers: ["personal"] },
  /** → `TvEnrollResponse`. L'échange, une fois : la TV passe aux profils. */
  tvEnroll: {
    method: "POST",
    path: "/api/family/tv/enroll",
    callers: ["tvLegacy", "tvPairing"],
    rateLimit: { max: 10, windowMs: HOUR },
  },
  /** → `TvProfilesDto`. */
  tvProfiles: { method: "GET", path: "/api/family/tv/profiles", callers: ["tvPairing"] },
  /** `OpenTvSessionBody` → `TvSessionDto`. Ferme la session de profil précédente de cette TV. */
  tvOpenSession: {
    method: "POST",
    path: "/api/family/tv/sessions",
    callers: ["tvPairing"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** `ManageUnlockBody` → `ManageUnlockResponse`. Le profil du propriétaire ou
   *  d'un membre, sur une TV ou (1.30.0, `family.profileManage`) un bureau,
   *  derrière SON PIN (`profileManage` : sans code, `family.manage_pin_required`) :
   *  la session gère avec SES droits, dix minutes prolongées à chaque geste. */
  tvManageUnlock: {
    method: "POST",
    path: "/api/family/tv/manage/unlock",
    callers: ["tvProfile", "desktopProfile"],
    rateLimit: { max: 20, windowMs: MINUTE },
  },
  // « Qui regarde ? » hors des TV (le bureau, `familyPickerContract.ts`) : la
  // SESSION PERSONNELLE de l'appareil seulement — jamais une session de profil,
  // jamais « voir en tant que » ; aucun PIN dans une URL.
  /** `?platform=` → `PickerProfilesDto`. La famille du compte, et le profil en
   *  cours sur CET appareil. */
  pickerProfiles: { method: "GET", path: "/api/family/picker/profiles", callers: ["personal"] },
  /** `PickProfileBody` → `PickedProfileDto`. SON profil : la session personnelle
   *  reprend, derrière SON PIN ; un autre : une session de profil (règles des TV)
   *  qui ferme la précédente de cet appareil. */
  pickProfile: {
    method: "POST",
    path: "/api/family/picker/sessions",
    callers: ["personal"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** → `PickerPreferenceDto`. « Qui regarde ? » au lancement, par plateforme. */
  pickerPreference: { method: "GET", path: "/api/family/picker/preference", callers: ["personal"] },
  /** `SetPickerPreferenceBody` → `PickerPreferenceDto`. Une préférence du COMPTE :
   *  elle vaut pour tous ses appareils de cette plateforme. */
  setPickerPreference: {
    method: "PUT",
    path: "/api/family/picker/preference",
    callers: ["personal"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** → `FamilySwitches`. */
  adminSwitches: { method: "GET", path: "/api/admin/family", callers: ["admin"] },
  /** `Partial<FamilySwitches>` → `FamilySwitches`. Couper coupe les sessions de profil concernées. */
  adminSetSwitches: { method: "PUT", path: "/api/admin/family", callers: ["admin"] },
  /** → `FamilyLaunchPolicy`. « Qui regarde ? » à l'ouverture, plateforme par
   *  plateforme (1.30.0, `family.pickerPolicy`) ; sa forme simple, un
   *  interrupteur et des cases (1.31.1, `family.launchPlatforms`). */
  adminLaunchPolicy: { method: "GET", path: "/api/admin/family/picker", callers: ["admin"] },
  /** `SetFamilyLaunchPolicyBody` → `FamilyLaunchPolicy`. Forme simple : `enabled`
   *  et les `platforms` cochées (proposé d'office ; chaque appareil garde sa case
   *  « Ne plus proposer »). Forme d'avant, appliquée aux cases : `off` décoche,
   *  `choice` coche selon `defaultOn` — le bureau règle aussi le navigateur.
   *  Aucune session n'est fermée : la règle vaut au PROCHAIN lancement. */
  adminSetLaunchPolicy: {
    method: "PUT",
    path: "/api/admin/family/picker",
    callers: ["admin"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  // Les droits de création (1.30.0, `family.creationRights`) : un administrateur en session personnelle.
  /** → `FamilyCreationDefaults`. Le défaut pour un compte `inherit` (NON pour les deux). */
  adminCreationDefaults: { method: "GET", path: "/api/admin/family/creation", callers: ["admin"] },
  /** `SetFamilyCreationDefaultsBody` → `FamilyCreationDefaults`. Rien de ce qui existe ne tombe. */
  adminSetCreationDefaults: {
    method: "PUT",
    path: "/api/admin/family/creation",
    callers: ["admin"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** → `AccountFamilyRightsDto` : les droits de création d'un compte et sa place dans une famille. */
  adminAccountRights: { method: "GET", path: "/api/admin/family/accounts/:userId", callers: ["admin"] },
  /** `SetAccountFamilyRightsBody` → `AccountFamilyRightsDto`. Jamais un invité (`family.guest_account`). */
  adminSetAccountRights: {
    method: "PUT",
    path: "/api/admin/family/accounts/:userId",
    callers: ["admin"],
    rateLimit: { max: 60, windowMs: MINUTE },
  },
  // Les familles composées par l'administration (1.50.0, `family.adminFamilies`, `familyAdmin.ts`) :
  // un administrateur en session personnelle — les SEULES routes qui visent une famille par son
  // identifiant. Aucune invitation : placé par l'administration, un compte est membre aussitôt.
  /** → `AdminFamiliesDto` : toutes les familles du serveur. */
  adminFamilies: { method: "GET", path: "/api/admin/family/families", callers: ["admin"] },
  /** `?q=` → `AdminFamilyCandidateDto[]` : les comptes du serveur, affinés par la saisie ; ceux
   *  déjà dans une famille sont rendus avec elle, et ne se placent pas ailleurs. */
  adminFamilyCandidates: {
    method: "GET",
    path: "/api/admin/family/families/candidates",
    callers: ["admin"],
    rateLimit: { max: 60, windowMs: MINUTE },
  },
  /** `AdminCreateFamilyBody` → `AdminFamilyDto`. Tout ou rien : un compte déjà dans une famille
   *  (`family.already_in_family` + `userId`), inconnu, désactivé, invité ou listé deux fois
   *  (`family.candidate_invalid` + `userId`), trop de profils (`family.full`) — rien n'est créé. */
  adminCreateFamily: {
    method: "POST",
    path: "/api/admin/family/families",
    callers: ["admin"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** → `{ dissolved: true }`. Comme le propriétaire : membres sortis, invités supprimés de Jellyfin. */
  adminDissolveFamily: {
    method: "DELETE",
    path: "/api/admin/family/families/:familyId",
    callers: ["admin"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** `AdminSetFamilyOwnerBody` → `AdminFamilyDto` (ajout du 04/12). Un MEMBRE de la famille en devient le
   *  propriétaire, l'ancien reste membre ; `family.not_found` si ce n'est pas un membre de CETTE famille. */
  adminSetFamilyOwner: {
    method: "PUT",
    path: "/api/admin/family/families/:familyId/owner",
    callers: ["admin"],
    rateLimit: { max: 30, windowMs: MINUTE },
  },
  /** `AdminFamilyMemberInput` → `AdminFamilyDto`. Un compte de plus, membre aussitôt
   *  (`family.already_member` s'il y est déjà, `family.already_in_family` s'il est ailleurs). */
  adminAddFamilyMember: {
    method: "POST",
    path: "/api/admin/family/families/:familyId/members",
    callers: ["admin"],
    rateLimit: { max: 60, windowMs: MINUTE },
  },
  /** `AdminSetFamilyMemberBody` → `AdminFamilyDto`. Le rôle (membre, parent) et « peut créer des
   *  invités » d'un membre ; jamais parent sous contrôle parental (`family.member_parental_refused`). */
  adminSetFamilyMember: {
    method: "PUT",
    path: "/api/admin/family/families/:familyId/members/:userId",
    callers: ["admin"],
    rateLimit: { max: 60, windowMs: MINUTE },
  },
  /** → `AdminFamilyDto`. Le membre sort (son compte Jellyfin n'est jamais touché, les invités
   *  qu'il a créés restent) ; le propriétaire ne se retire pas (`family.owner_must_dissolve`). */
  adminRemoveFamilyMember: {
    method: "DELETE",
    path: "/api/admin/family/families/:familyId/members/:userId",
    callers: ["admin"],
    rateLimit: { max: 60, windowMs: MINUTE },
  },
} as const satisfies Record<string, FamilyRouteSpec>;

export type FamilyRouteName = keyof typeof FAMILY_ROUTES;

/** Le chemin d'une route, paramètres remplis (encodés). Un paramètre manquant
 *  est une faute de programmation : on lève plutôt que d'appeler `/undefined`. */
export function familyPath(name: FamilyRouteName, params: Record<string, string> = {}): string {
  return FAMILY_ROUTES[name].path.replace(/:([A-Za-z]+)/g, (_match, key: string) => {
    const value = params[key];
    if (value === undefined || value === "") throw new Error(`familyPath(${name}) : paramètre « ${key} » manquant`);
    return encodeURIComponent(value);
  });
}

/** Le préfixe sous lequel le serveur range ces routes, et le reste du chemin. */
export function splitFamilyPath(path: string): { prefix: "/api/family" | "/api/admin"; rest: string } {
  const prefix = path.startsWith("/api/family") ? "/api/family" : "/api/admin";
  const rest = path.slice(prefix.length);
  return { prefix, rest: rest === "" ? "/" : rest };
}
