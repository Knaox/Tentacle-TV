import { z } from "zod";
import {
  ADMIN_FAMILY_MEMBER_ROLES,
  FAMILY_GUEST_PHOTO_MAX_BASE64,
  FAMILY_GUEST_PHOTO_TYPES,
  FAMILY_MAX_PROFILES,
  FAMILY_PROFILE_COLORS,
  FAMILY_PROFILES_LIMIT_MIN,
} from "../../family/familyContract";
import { FAMILY_LAUNCH_ASK_PLATFORMS, FAMILY_PICKER_PLATFORMS, FAMILY_PICKER_PREFERENCE_PLATFORMS } from "../../family/familyPickerContract";
import { FAMILY_CREATION_RIGHT_VALUES } from "../../family/familyRoles";

/**
 * Les corps et paramètres des routes de la Famille, validés à l'entrée — la
 * forme seulement : le SENS (PIN de quatre chiffres, nom d'invité, droits de
 * l'appelant) est jugé par les règles (`family/familyRules.ts`) et les
 * services, pour rendre le bon code d'erreur. Les clés inconnues sont
 * ignorées (un client plus récent ne casse pas un serveur plus ancien).
 */

/** Un identifiant de compte Jellyfin (avec ou sans tirets). */
export const userIdSchema = z.string().min(1).max(80).regex(/^[A-Za-z0-9-]+$/);

/** Un identifiant d'invitation : 128 bits en base64url — dans le CORPS, jamais
 *  dans l'URL (le serveur journalise ses URL). */
export const invitationIdSchema = z.string().min(16).max(64).regex(/^[A-Za-z0-9_-]+$/);

export const invitationActionBodySchema = z.object({ id: invitationIdSchema });

/** Une famille (cuid). */
export const familyIdSchema = z.string().min(1).max(191).regex(/^[A-Za-z0-9_-]+$/);

/** `null` retire le PIN ; la forme (quatre chiffres) est jugée par `isValidPin`. */
export const setPinBodySchema = z.object({ pin: z.union([z.string().max(16), z.null()]) });

/** Son PIN : le nouveau, et l'actuel s'il en a un. Un identifiant glissé dans
 *  le corps est ignoré — l'acteur vient du jeton. */
/** La photo d'un invité : du base64 nu (sans préfixe `data:`), d'un format que Jellyfin lit. */
export const setGuestPhotoBodySchema = z.object({
  image: z.string().min(64).max(FAMILY_GUEST_PHOTO_MAX_BASE64).regex(/^[A-Za-z0-9+/]+={0,2}$/),
  type: z.enum(FAMILY_GUEST_PHOTO_TYPES),
});

export const setOwnPinBodySchema = setPinBodySchema.extend({ currentPin: z.string().max(16).optional() });

export const createGuestBodySchema = z.object({
  name: z.string().max(200),
  color: z.enum(FAMILY_PROFILE_COLORS),
});

export const inviteBodySchema = z.object({ userId: userIdSchema });

/** Les droits d'un membre : seuls les champs présents changent. */
export const setMemberRightsBodySchema = z.object({ createGuests: z.boolean().optional() });

/** Les droits d'un invité : seuls les champs présents changent. */
export const setGuestRightsBodySchema = z.object({ requestTitles: z.boolean().optional() });

/** Le rôle d'un membre (1.30.0) : parent ou non. */
export const setMemberRoleBodySchema = z.object({ parent: z.boolean() });

/** Le défaut des droits de création (1.30.0) : seuls les champs présents changent. */
export const creationDefaultsBodySchema = z.object({
  createFamily: z.boolean().optional(),
  createGuests: z.boolean().optional(),
  grantGuestRequests: z.boolean().optional(),
});

/** Les droits de création d'un compte (1.30.0) : seuls les champs présents changent. */
export const accountCreationRightsBodySchema = z.object({
  createFamily: z.enum(FAMILY_CREATION_RIGHT_VALUES).optional(),
  createGuests: z.enum(FAMILY_CREATION_RIGHT_VALUES).optional(),
  grantGuestRequests: z.enum(FAMILY_CREATION_RIGHT_VALUES).optional(),
});

// Les familles composées par l'administration (1.50.0, `family.adminFamilies`). La taille de la
// liste n'est bornée que contre l'abus : la LIMITE de profils est jugée par le service (`family.full`).
const adminMemberRoleSchema = z.enum(ADMIN_FAMILY_MEMBER_ROLES);

export const adminFamilyMemberBodySchema = z.object({
  userId: userIdSchema,
  role: adminMemberRoleSchema.optional(),
  createGuests: z.boolean().optional(),
});

export const adminCreateFamilyBodySchema = z.object({
  ownerUserId: userIdSchema,
  members: z.array(adminFamilyMemberBodySchema).max(50),
});

export const adminSetFamilyMemberBodySchema = z.object({
  role: adminMemberRoleSchema.optional(),
  createGuests: z.boolean().optional(),
});

export const adminSetFamilyOwnerBodySchema = z.object({ userId: userIdSchema, formerOwnerRole: adminMemberRoleSchema.optional() });

export const dissolveBodySchema = z.object({ confirm: z.literal("dissolve") });

export const candidatesQuerySchema = z.object({ q: z.string().max(100).optional() });

export const openTvSessionBodySchema = z.object({
  profileId: userIdSchema,
  pin: z.string().max(16).optional(),
  remember: z.boolean().optional(),
});

export const manageUnlockBodySchema = z.object({ pin: z.string().max(16).optional() });

/** « Qui regarde ? » hors des TV : une plateforme de la liste FERMÉE. */
const pickerPlatformSchema = z.enum(FAMILY_PICKER_PLATFORMS);

export const pickerQuerySchema = z.object({ platform: pickerPlatformSchema });

/** Le nom d'appareil est nettoyé par le service (`pickerDeviceName`) ; ici, la taille seulement. */
export const pickProfileBodySchema = z.object({
  platform: pickerPlatformSchema,
  profileId: userIdSchema,
  pin: z.string().max(16).optional(),
  deviceName: z.string().max(200).optional(),
});

/** L'ancienne préférence du compte : le bureau seul (`FAMILY_PICKER_PREFERENCE_PLATFORMS`). */
export const setPickerPreferenceBodySchema = z.object({ platform: z.enum(FAMILY_PICKER_PREFERENCE_PLATFORMS), atLaunch: z.boolean() });

export const adminSwitchesBodySchema = z.object({
  families: z.boolean().optional(),
  guests: z.boolean().optional(),
  guestRequests: z.boolean().optional(),
  /** 1.50.0 (`family.profilesLimit`) : les profils d'une famille, au plus. */
  maxProfiles: z.number().int().min(FAMILY_PROFILES_LIMIT_MIN).max(FAMILY_MAX_PROFILES).optional(),
});

const launchModeSchema = z.enum(["off", "choice"]);

/** La politique de l'administration : seulement ce qui change — la forme d'avant (le bureau a un
 *  défaut, les TV non) ou la forme simple (1.31.1 : l'interrupteur général, les plateformes cochées). */
export const adminLaunchPolicyBodySchema = z.object({
  desktop: z.object({ mode: launchModeSchema.optional(), defaultOn: z.boolean().optional() }).optional(),
  tv: z.object({ mode: launchModeSchema.optional() }).optional(),
  enabled: z.boolean().optional(),
  platforms: z.object(
    Object.fromEntries(FAMILY_LAUNCH_ASK_PLATFORMS.map((platform) => [platform, z.boolean().optional()])) as
      Record<(typeof FAMILY_LAUNCH_ASK_PLATFORMS)[number], z.ZodOptional<z.ZodBoolean>>,
  ).strict().optional(),
});
