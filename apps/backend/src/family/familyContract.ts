/**
 * La Famille — le CONTRAT (v2) entre le serveur et les clients : limites,
 * réponses et corps. Les limites (bornes, délais) : `familyLimits.ts`,
 * ré-exportées ici ; la TV : `familyTvContract.ts` ; « Qui regarde ? » sur le
 * bureau : `familyPickerContract.ts` ; codes d'erreur, temps
 * réel et notifications : `familyProtocol.ts` ; routes et appelants :
 * `familyRoutes.ts` ; règles pures : `familyRules.ts` et `familyRights.ts`.
 * Carnet complet : docs/FAMILLE.md.
 *
 * MIROIR : `apps/backend/src/family/` en porte la copie octet pour octet (le
 * backend ne dépend pas de `@tentacle-tv/shared`). On modifie ICI, on recopie
 * là-bas :
 *
 *   cp packages/shared/src/family/family{Contract,Limits,Parental,Roles,Bodies,Libraries,Admin,TvContract,PickerContract,Protocol,Routes,Callers,Rules,Rights}.ts apps/backend/src/family/
 *
 * UNE famille par compte, PARTAGÉE par tous ses membres (v2). Trois rôles :
 * - le PROPRIÉTAIRE l'a créée : il invite, annule une invitation, retire un
 *   membre, règle les droits des membres et dissout — il ne la quitte pas ;
 * - le MEMBRE, un compte existant qui a accepté une invitation : il voit toute
 *   la famille, ses TV la montrent, il crée des invités si le propriétaire le
 *   lui permet, et ne gère que ceux-là — un membre que le propriétaire a nommé
 *   PARENT (1.30.0, `familyRoles.ts`) gère en plus les enfants : tous les
 *   invités et le contrôle parental des membres mineurs ;
 * - l'INVITÉ, un vrai compte Jellyfin créé par le serveur, caché, au mot de
 *   passe jeté : seules les TV de la famille l'ouvrent.
 * Un compte n'appartient qu'à UNE famille, propriétaire OU membre : la base
 * l'impose. Tout se décide côté serveur, à l'identique en HTTP et en HTTPS :
 * aucun jeton ni PIN dans une URL.
 */

/** Version du contrat, rendue par `/api/config` et chaque réponse de la Famille.
 *  2 : famille partagée, une famille par compte, droits des membres. */
export const FAMILY_CONTRACT_VERSION = 2;

// Les limites (`familyLimits.ts`), le contrôle parental des invités (`familyParental.ts`), les
// rôles et droits de création (`familyRoles.ts`) et les corps des requêtes (`familyBodies.ts`),
// ré-exportés ici — `import { FAMILY_… } from "./familyContract"` reste valable partout. Les familles
// composées par l'administration (1.50.0, `family.adminFamilies`) : `familyAdmin.ts`.
export * from "./familyLimits";
export * from "./familyParental";
export * from "./familyRoles";
export * from "./familyBodies";
export * from "./familyLibraries";
export * from "./familyAdmin";
import type { GuestParentalCeiling, GuestParentalControls } from "./familyParental";
import type { FamilyCreationAllowed } from "./familyRoles";

/** Les couleurs d'un profil — des NOMS de jetons, chaque client les peint. */
export const FAMILY_PROFILE_COLORS = ["violet", "pink", "blue", "teal", "green", "amber", "orange", "red"] as const;
export type FamilyProfileColor = (typeof FAMILY_PROFILE_COLORS)[number];

export type FamilyProfileKind = "owner" | "member" | "guest";

/** Le rôle d'un compte dans SA famille (il n'en a qu'une). */
export type FamilyRole = "owner" | "member";

/** Les deux interrupteurs de l'administration, ACTIVÉS par défaut. Couper
 *  « families » coupe membres ET invités ; « guests » les seuls invités. */
export interface FamilySwitches {
  families: boolean;
  guests: boolean;
  /** 1.30.0 (`family.guestRequestsAdmin`) : « Les invités peuvent demander des films ». COUPÉ
   *  tant que l'administration ne l'a pas allumé — mise à jour comprise. Coupé : aucune famille
   *  ne donne ce droit, et les invités qui l'avaient le voient SUSPENDU (`FamilyGuestRights`).
   *  Absent : serveur d'avant, le droit d'invité se règle comme alors. */
  guestRequests?: boolean;
}

/** `GET|PUT /api/admin/family` : les interrupteurs, et ce que l'administration doit savoir pour
 *  les montrer. */
export interface FamilyAdminSwitchesDto extends FamilySwitches {
  /** 1.30.0 : une extension active et configurée sait demander un titre (`hasRequestExtension`).
   *  Faux ou absent : l'interrupteur `guestRequests` ne se montre pas. */
  requestExtension?: boolean;
  /** 1.50.0 (`family.profilesLimit`) : les profils d'une famille, au plus, propriétaire compris —
   *  de `FAMILY_PROFILES_LIMIT_MIN` à `FAMILY_MAX_PROFILES` (le défaut). Absent : serveur d'avant,
   *  `FAMILY_MAX_PROFILES`. Se règle par `PUT` avec les interrupteurs (`{ maxProfiles }`). */
  maxProfiles?: number;
}

/** `GET /api/config` → `features.family`. ABSENT : serveur d'avant la Famille
 *  (aucun minServer imposé — le client ne montre alors rien de la Famille). */
export interface FamilyCapability {
  v: number;
  enabled: boolean;
  guests: boolean;
  /** v2 : le droit d'invité « peut demander » a un sens ici — la Famille et
   *  les invités allumés, ET une extension active et configurée sait demander
   *  un titre (contrat `titles`, sa route `request`). Faux : les clients
   *  n'offrent pas l'interrupteur. Toujours rendu par un serveur v2 ; absent :
   *  non. 1.30.0 (`family.guestRequestsAdmin`) : faux aussi tant que l'administration n'a pas
   *  allumé `FamilySwitches.guestRequests` — un client d'avant cache alors la case ; le compte
   *  qui AGIT doit EN PLUS en avoir le droit (`FamilyAccountDto.creation.grantGuestRequests`). */
  guestRequests?: boolean;
}

/** Les droits que le propriétaire donne à UN membre — tous COUPÉS par défaut,
 *  réglables depuis le web, le bureau, le mobile et la TV. Retirer un droit
 *  ne supprime rien : le membre ne peut plus, c'est tout. */
export interface FamilyMemberRights {
  /** Créer des invités, dans la limite de la famille (trois, tous créateurs
   *  confondus) — et gérer ceux qu'il a créés. */
  createGuests: boolean;
}

export const FAMILY_DEFAULT_MEMBER_RIGHTS: Readonly<FamilyMemberRights> = { createGuests: false };

/**
 * Les droits que le propriétaire — et LUI SEUL — donne à UN invité, COUPÉS par
 * défaut. `requestTitles` (« peut demander des films ») : la session de cet
 * invité utilise les EXTENSIONS à SON PROPRE NOM — sur les routes d'extension
 * (`/api/plugins/…`) et nulle part ailleurs ; l'extension y reçoit l'invité
 * lui-même (jamais administrateur), sous le nom de son compte Jellyfin. Sans
 * le droit : aucune extension, comme si le serveur n'en avait pas. Le retirer
 * coupe à l'appel suivant, et la session de l'invité l'apprend par
 * `family:update`. Proposé seulement si une extension sait demander un titre
 * (`FamilyCapability.guestRequests`).
 */
export interface FamilyGuestRights {
  /** 1.30.0 : la valeur EN VIGUEUR — la case cochée, ET l'administration qui le permet encore
   *  (interrupteur allumé, droit du compte qui l'a donné). */
  requestTitles: boolean;
  /** 1.30.0 (`family.guestRequestsAdmin`) : la case est cochée mais SUSPENDUE — interrupteur
   *  coupé, ou le compte qui l'a donnée a perdu le droit. Gardée : rallumé, l'invité retrouve
   *  son droit sans qu'on le règle de nouveau. Absent : non. */
  suspended?: boolean;
}

export const FAMILY_DEFAULT_GUEST_RIGHTS: Readonly<FamilyGuestRights> = { requestTitles: false };

/**
 * Ce que PEUT un compte dans sa famille, d'après son rôle (`familyRightsOf`).
 * Le serveur le revérifie à chaque geste ; un client s'en sert pour ne pas
 * offrir un geste voué au refus.
 */
export interface FamilyRights {
  /** Le propriétaire : inviter, annuler une invitation, retirer un membre,
   *  régler les droits des membres, dissoudre. */
  manageMembers: boolean;
  /** Créer un invité : le propriétaire, ou un membre à qui il l'a permis — si
   *  l'administration laisse la Famille et les invités allumés. La place
   *  (`limits`) se juge à part. */
  createGuests: boolean;
  /** Supprimer un invité et poser son PIN : `all` (le propriétaire), `own` (un
   *  membre : les invités qu'il a créés, même si on lui a retiré le droit d'en
   *  créer), `none`. Règle : `canManageGuest`. */
  manageGuests: "all" | "own" | "none";
  /** 1.30.0 (`family.roles`) : nommer ou retirer un parent — le propriétaire seul. Absent : non. */
  manageRoles?: boolean;
  /** 1.30.0 (`family.memberParental`) : le contrôle parental des membres mineurs — le
   *  propriétaire et les parents. Absent : non. */
  manageMinors?: boolean;
}

/** Un profil de la famille, tel que le web, le bureau, le mobile et la
 *  gestion des profils de la TV le montrent. */
export interface FamilyProfileDto {
  /** L'identifiant du profil : son compte Jellyfin. */
  userId: string;
  kind: FamilyProfileKind;
  name: string;
  color: FamilyProfileColor;
  hasPin: boolean;
  /** L'avatar Jellyfin (`PrimaryImageTag`) ; null sans photo. Un invité a la
   *  sienne depuis la 1.30.0 (`setGuestPhoto`) ; un serveur d'avant rend null. */
  imageTag: string | null;
  /** Arrivée dans la famille (ISO) ; null pour le propriétaire. */
  since: string | null;
  /** Un invité : le compte qui l'a créé (le propriétaire, ou un membre) ; null sinon. */
  createdBy: string | null;
  /** Le nom de ce créateur (« ajouté par … »), même s'il a quitté la famille ; null sinon. */
  createdByName: string | null;
  /** Un membre : ce que le propriétaire lui permet ; null pour le propriétaire et les invités. */
  rights: FamilyMemberRights | null;
  /** Un invité : ce que le propriétaire lui permet ; null sinon (absent : aucun droit). */
  guestRights?: FamilyGuestRights | null;
  /** Un membre (1.30.0, `family.roles`) : le propriétaire l'a nommé PARENT. Absent : non. */
  parent?: boolean;
  /** Un invité (1.30.0), rendu SEULEMENT à qui peut le régler (absent sinon) : le
   *  contrôle parental VOULU, puis le plafond de son créateur (null : Jellyfin muet).
   *  Un MEMBRE qui peut être restreint (`family.memberParental`), rendu au propriétaire
   *  et aux parents seulement : le contrôle voulu (`GUEST_PARENTAL_NONE` : aucun), et
   *  pour plafond SA politique de base, celle que règle l'administrateur. */
  parental?: GuestParentalControls | null;
  parentalCeiling?: GuestParentalCeiling | null;
  /** 1.30.0 (`family.promptsReset`) : « Reproposer le code PIN et la photo » a été demandé à
   *  cette date (ISO) — un appareil qui a retenu « Plus tard » AVANT la repropose une fois.
   *  Null : jamais ; absent : serveur d'avant. */
  promptsResetAt?: string | null;
}

/** `resetPrompts` → la date posée (ISO). */
export interface PromptsResetDto {
  promptsResetAt: string;
}

export interface OutgoingInvitationDto {
  id: string;
  inviteeUserId: string;
  inviteeName: string;
  createdAt: string;
  expiresAt: string;
}

/**
 * LA famille d'un compte — la MÊME pour son propriétaire et pour chacun de ses
 * membres : le propriétaire en tête, puis les membres, puis les invités.
 */
export interface FamilyDto {
  id: string;
  /** Le rôle de CE compte. */
  role: FamilyRole;
  /** 1.30.0 (`family.roles`) : CE compte, membre, est parent. Absent : non. */
  parent?: boolean;
  owner: { userId: string; name: string };
  profiles: FamilyProfileDto[];
  /** Les invitations en attente : rendues au propriétaire seulement (vide pour un membre). */
  pendingInvitations: OutgoingInvitationDto[];
  /** Ce que CE compte peut y faire. */
  rights: FamilyRights;
  createdAt: string;
  /** L'arrivée de CE compte (ISO) ; null pour le propriétaire. */
  since: string | null;
}

/** @deprecated v1 — lire `FamilyOverviewDto.family` (rôle `owner`), retiré ensuite. */
export interface OwnedFamilyDto {
  id: string;
  profiles: FamilyProfileDto[];
  pendingInvitations: OutgoingInvitationDto[];
  createdAt: string;
}

/** La famille qu'un compte vient de rejoindre (`acceptInvite`). */
export interface FamilyMembershipDto {
  familyId: string;
  ownerUserId: string;
  ownerName: string;
  since: string;
}

/** Une invitation reçue, en attente. */
export interface IncomingInvitationDto {
  id: string;
  familyId: string;
  ownerUserId: string;
  ownerName: string;
  createdAt: string;
  expiresAt: string;
  /** « Plus tard » : l'affiche ne revient pas avant (ISO) ; null sinon. */
  snoozedUntil: string | null;
}

export interface FamilyAccountDto {
  /** Ce compte peut posséder une famille : ni invité, ni compte de
   *  démonstration, ni MEMBRE d'une famille (un membre n'en crée pas). Vrai
   *  pour le propriétaire de la sienne. */
  canOwn: boolean;
  /** Ce compte peut être invité et accepter : ni invité, ni compte de
   *  démonstration, ni déjà dans une famille. */
  canJoin: boolean;
  /** Compte de démonstration de la revue Apple : il ne crée RIEN — ni
   *  famille, ni invité, ni invitation (`family.review_account`). */
  reviewAccount: boolean;
  /** Ce compte a posé un PIN pour lui-même. */
  hasPin: boolean;
  /** La session de la requête peut faire les gestes PERSONNELS (accepter,
   *  refuser, quitter, son PIN, dissoudre) : web, bureau, mobile seulement. */
  personalSession: boolean;
  /** 1.30.0 (`family.profileManage`) : une SESSION DE PROFIL (TV, bureau) qui gère, la gestion
   *  ouverte par SON code — les gestes de son rôle, sans les gestes personnels. Absent : non. */
  managing?: boolean;
  /** 1.30.0 (`family.creationRights`) : ce que l'administration permet à CE compte de
   *  créer, interrupteurs compris. Absent : serveur d'avant, rien ne s'y garde. */
  creation?: FamilyCreationAllowed;
}

/** `GET /api/family` — l'état de la Famille pour ce compte. */
export interface FamilyOverviewDto {
  v: number;
  switches: FamilySwitches;
  account: FamilyAccountDto;
  /** LA famille de ce compte, qu'il en soit propriétaire ou membre ; null s'il n'en a pas. */
  family: FamilyDto | null;
  /** @deprecated v1 — `family` quand `family.role === "owner"`. */
  owned: OwnedFamilyDto | null;
  /** @deprecated v1 — `family` quand `family.role === "member"` (une entrée au plus). */
  memberships: FamilyMembershipDto[];
  /** Vide hors session personnelle, et pour un compte déjà dans une famille :
   *  une TV ne montre jamais d'invitation. */
  incoming: IncomingInvitationDto[];
  /** `maxProfiles` : la limite EN VIGUEUR — celle de l'administration depuis 1.50.0
   *  (`family.profilesLimit`), sinon `FAMILY_MAX_PROFILES`. */
  limits: { maxProfiles: number; maxGuests: number };
}

/** `available` : invitable ; `in_family` : déjà dans une famille (n'importe
 *  laquelle) ; `invited` : une invitation de VOTRE famille l'attend déjà.
 *  Seul `available` s'invite. */
export type FamilyCandidateStatus = "available" | "in_family" | "invited";

export interface FamilyCandidateDto {
  userId: string;
  name: string;
  imageTag: string | null;
  status: FamilyCandidateStatus;
}
