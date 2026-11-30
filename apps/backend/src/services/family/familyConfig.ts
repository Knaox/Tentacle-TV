import { getConfigValue, setConfigValue } from "../configStore";
import { getPrisma, hasPrisma } from "../db";
import { hasRequestExtension } from "../pluginRequests";
import { FAMILY_CONTRACT_VERSION, FAMILY_MAX_PROFILES, type FamilyCapability, type FamilySwitches } from "../../family/familyContract";
import { familyProfilesLimitOf } from "../../family/familyRules";
import { isCapabilityDeclared } from "../../serverCapabilities/declaredCapabilities";
import { FamilyFailure } from "./familyErrors";

/**
 * Les deux interrupteurs de l'administration, dans `server_config` — ACTIVÉS
 * tant que l'administrateur ne les a pas coupés (clé absente = oui). Couper
 * « Familles » coupe membres ET invités ; « Profils invités », les invités
 * seuls. La session du propriétaire sur sa propre TV reste.
 *
 * 1.30.0 : « Les invités peuvent demander des films » (`guestRequests`), à l'inverse COUPÉ
 * tant que l'administrateur ne l'a pas allumé (clé absente = non, mise à jour comprise —
 * décision de Damien du 2026-10-16) : `familyGuestRequests.ts`.
 */

export const FAMILY_ENABLED_KEY = "family_enabled";
export const FAMILY_GUESTS_KEY = "family_guests_enabled";
export const FAMILY_GUEST_REQUESTS_KEY = "family_guest_requests_enabled";
/** 1.50.0 (`family.profilesLimit`) : la limite de profils par famille ; absente = le plafond. */
export const FAMILY_MAX_PROFILES_KEY = "family_max_profiles";

/**
 * La limite de profils par famille EN VIGUEUR (propriétaire compris, invitations en attente
 * comptées) : celle de l'administration, bornée (`familyProfilesLimitOf`) — seulement si ce
 * serveur déclare `family.profilesLimit`, sinon le plafond d'avant.
 */
export function getFamilyProfilesLimit(): number {
  if (!isCapabilityDeclared("family.profilesLimit")) return FAMILY_MAX_PROFILES;
  return familyProfilesLimitOf(getConfigValue(FAMILY_MAX_PROFILES_KEY));
}

/** Pose la limite (déjà validée par le schéma du corps) ; rend celle qui vaut désormais. */
export async function setFamilyProfilesLimit(maxProfiles: number): Promise<number> {
  await setConfigValue(FAMILY_MAX_PROFILES_KEY, String(familyProfilesLimitOf(maxProfiles)));
  return getFamilyProfilesLimit();
}

export function getFamilySwitches(): FamilySwitches {
  return {
    families: getConfigValue(FAMILY_ENABLED_KEY) !== "false",
    guests: getConfigValue(FAMILY_GUESTS_KEY) !== "false",
    guestRequests: getConfigValue(FAMILY_GUEST_REQUESTS_KEY) === "true",
  };
}

/** `/api/config` › `features.family` : ce que le serveur sait faire, et permet. */
export function familyCapability(): FamilyCapability {
  const switches = getFamilySwitches();
  const guests = switches.families && switches.guests;
  // « Peut demander » n'a de sens que si une extension sait demander un titre — et, 1.30.0,
  // si l'administration l'a allumé : un client d'avant cache alors la case.
  const guestRequests = guests && switches.guestRequests === true && hasRequestExtension();
  return { v: FAMILY_CONTRACT_VERSION, enabled: switches.families, guests, guestRequests };
}

export async function setFamilySwitches(patch: Partial<FamilySwitches>): Promise<FamilySwitches> {
  if (patch.families !== undefined) await setConfigValue(FAMILY_ENABLED_KEY, String(patch.families));
  if (patch.guests !== undefined) await setConfigValue(FAMILY_GUESTS_KEY, String(patch.guests));
  if (patch.guestRequests !== undefined) await setConfigValue(FAMILY_GUEST_REQUESTS_KEY, String(patch.guestRequests));
  return getFamilySwitches();
}

/** Les gestes sur les membres exigent la Famille active. */
export function requireFamilies(): void {
  if (!getFamilySwitches().families) throw new FamilyFailure("family.disabled", "Familles coupées par l'administration");
}

/** Les gestes sur les invités exigent les deux interrupteurs. */
export function requireGuests(): void {
  requireFamilies();
  if (!getFamilySwitches().guests) throw new FamilyFailure("family.guests_disabled", "Profils invités coupés par l'administration");
}

// ── Le compte de démonstration de la revue Apple ─────────────────────────────

/**
 * Le compte que l'administration a désigné pour le provisionnement
 * (`provisioning_codes.jellyfinUserId`) — celui des relecteurs d'Apple. Il ne
 * crée RIEN chez Jellyfin : ses invités sont virtuels, il n'invite personne et
 * n'est jamais invité. Gardé une minute ; `forgetReviewAccount` après un
 * changement du provisionnement.
 */
const REVIEW_TTL_MS = 60_000;
/** Le compte du mode démonstration (`DEMO_MODE`), le cas échéant. */
const DEMO_USER_ID = "demo-user-001";
let reviewCache: { userId: string | null; expiresAt: number } | null = null;

async function reviewAccountId(): Promise<string | null> {
  const now = Date.now();
  if (reviewCache && reviewCache.expiresAt > now) return reviewCache.userId;
  if (!hasPrisma()) return null;
  try {
    // La même ligne que l'admin du provisionnement (`adminProvisioning.ts`).
    const row = await getPrisma().provisioningCode.findFirst({ select: { jellyfinUserId: true }, orderBy: { id: "asc" } });
    reviewCache = { userId: row?.jellyfinUserId ?? null, expiresAt: now + REVIEW_TTL_MS };
  } catch {
    // Base muette : on garde la dernière réponse connue, sinon personne.
    return reviewCache?.userId ?? null;
  }
  return reviewCache.userId;
}

export async function isReviewAccount(userId: string): Promise<boolean> {
  if (userId === DEMO_USER_ID) return true;
  const reviewId = await reviewAccountId();
  return reviewId !== null && reviewId.replace(/-/g, "").toLowerCase() === userId.replace(/-/g, "").toLowerCase();
}

export function forgetReviewAccount(): void {
  reviewCache = null;
}

/** Le compte de démonstration ne fait AUCUN geste de propriétaire (SEC-F-28). */
export async function refuseReviewAccount(userId: string): Promise<void> {
  if (await isReviewAccount(userId)) {
    throw new FamilyFailure("family.review_account", "Compte de démonstration : aucun geste de propriétaire");
  }
}
