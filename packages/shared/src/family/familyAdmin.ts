/**
 * La Famille — les familles COMPOSÉES PAR L'ADMINISTRATION (serveur 1.50.0,
 * capacité `family.adminFamilies`). Partie du contrat : `familyContract.ts` le
 * ré-exporte. Carnet : docs/FAMILLE.md, « Les familles de l'administration ».
 *
 * Un administrateur, en session PERSONNELLE (appelant `admin` : jamais une TV,
 * un profil ni « voir en tant que »), compose une famille : il choisit les
 * comptes, dit lequel est le PROPRIÉTAIRE, et le rôle des autres (membre, ou
 * membre nommé PARENT). Aucune invitation : composée par l'administration,
 * l'adhésion vaut acceptée — à leur prochaine connexion les comptes voient
 * « Qui regarde ? » (selon la règle d'ouverture de l'administration), et le
 * rappel `familyPin` (« posez votre code PIN », masquable par le compte) leur
 * est proposé comme à tout membre d'une famille.
 *
 * - UNE famille par compte, tenue par la base : un compte déjà dans une
 *   famille (propriétaire ou membre) fait refuser TOUT le geste
 *   (`family.already_in_family`, `userId` dit lequel) — rien n'est créé à demi.
 * - L'administration décide : le droit de compte « fonder une famille » du
 *   propriétaire choisi n'est PAS exigé. Les interrupteurs restent maîtres
 *   (`family.disabled`), la limite de profils aussi (`family.full`).
 * - Ce qui existe reste : invités, codes PIN, contrôle parental et photos
 *   d'une famille retouchée ne bougent pas ; les invitations REÇUES par un
 *   compte que l'administration place sont closes (il n'en rejoindra pas
 *   d'autre), celles que la famille a envoyées restent.
 * - Le propriétaire se choisit à la création, et se CHANGE (`adminSetFamilyOwner`) : un membre le
 *   devient, l'ancien reste membre ; ses invités restent les siens, les invitations en attente passent
 *   au nouveau. Jamais un membre sous contrôle parental (`family.member_parental_refused`).
 * - Ces routes visent une famille par son identifiant (`:familyId`) : c'est
 *   l'exception de l'administration — partout ailleurs, la famille est celle
 *   du porteur du jeton.
 *
 * MIROIR : `apps/backend/src/family/familyAdmin.ts`, octet pour octet
 * (commande de recopie : l'en-tête de `familyContract.ts`).
 */

import type { FamilyProfileDto, FamilyRole, FamilySwitches, OutgoingInvitationDto } from "./familyContract";

/** Le rôle qu'un administrateur donne à un compte qui n'est pas le propriétaire. */
export const ADMIN_FAMILY_MEMBER_ROLES = ["member", "parent"] as const;
export type AdminFamilyMemberRole = (typeof ADMIN_FAMILY_MEMBER_ROLES)[number];

/** Un compte placé dans une famille par l'administration. */
export interface AdminFamilyMemberInput {
  userId: string;
  /** Absent : `member`. `parent` : le membre gère les invités et les membres mineurs. */
  role?: AdminFamilyMemberRole;
  /** « Peut créer des profils invités » — la permission que donne d'ordinaire le
   *  propriétaire (`FamilyMemberRights.createGuests`). Absent : non. Le droit de
   *  COMPTE (`family.creationRights`) reste exigé au moment de créer. */
  createGuests?: boolean;
}

/** `adminCreateFamily`. Le propriétaire n'est pas répété dans `members` ; aucun
 *  compte deux fois (`family.candidate_invalid`). `members` peut être vide. */
export interface AdminCreateFamilyBody {
  ownerUserId: string;
  members: AdminFamilyMemberInput[];
}

/** `adminSetFamilyMember` : seuls les champs présents changent. */
export interface AdminSetFamilyMemberBody {
  role?: AdminFamilyMemberRole;
  createGuests?: boolean;
}

/** `adminSetFamilyOwner` : un MEMBRE de cette famille en devient le propriétaire ; l'ancien propriétaire
 *  y reste, membre (`formerOwnerRole`, défaut `member`). Les invités qu'il avait créés restent les siens. */
export interface AdminSetFamilyOwnerBody {
  userId: string;
  formerOwnerRole?: AdminFamilyMemberRole;
}

/** Une famille du serveur, vue par l'administration : propriétaire en tête,
 *  puis membres, puis invités (`FamilyProfileDto`, sans l'état du contrôle
 *  parental), et les invitations qu'elle a encore en attente. */
export interface AdminFamilyDto {
  id: string;
  owner: { userId: string; name: string };
  profiles: FamilyProfileDto[];
  pendingInvitations: OutgoingInvitationDto[];
  createdAt: string;
}

/** `adminFamilies` : toutes les familles, de la plus ancienne à la plus récente. */
export interface AdminFamiliesDto {
  v: number;
  switches: FamilySwitches;
  families: AdminFamilyDto[];
  /** La limite EN VIGUEUR (`family.profilesLimit`), propriétaire compris. */
  limits: { maxProfiles: number; maxGuests: number };
}

/** Un compte que l'administration peut placer : jamais un invité de la
 *  Famille, un compte désactivé ni le compte de démonstration. */
export interface AdminFamilyCandidateDto {
  userId: string;
  name: string;
  imageTag: string | null;
  isAdministrator: boolean;
  /** Null : libre. Sinon la famille où il est déjà — il ne se place pas ailleurs. */
  family: { id: string; role: FamilyRole; ownerName: string } | null;
}
