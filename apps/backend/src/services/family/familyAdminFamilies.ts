import { randomUUID } from "crypto";
import { getPrisma } from "../db";
import { getJellyfinUsers, type CachedJellyfinUser } from "../watchTogether/usersCache";
import {
  FAMILY_CONTRACT_VERSION,
  FAMILY_MAX_GUESTS,
  type AdminCreateFamilyBody,
  type AdminFamiliesDto,
  type AdminFamilyDto,
} from "../../family/familyContract";
import type { FamilyErrorCode } from "../../family/familyProtocol";
import { getFamilyProfilesLimit, getFamilySwitches, isReviewAccount, requireFamilies, requireGuests } from "./familyConfig";
import { FamilyFailure } from "./familyErrors";
import { isFamilyGuest } from "./familyGuestMarkers";
import { guestRightsOf } from "./familyGuestRequests";
import { type Actor, closeIncomingInvitations } from "./familyInvitations";
import { withFamilyLock } from "./familyLock";
import { dissolveFamilyAsAdmin } from "./familyMembers";
import { familyUpdate } from "./familyNotify";
import { pendingOf, profileDtos } from "./familyOverview";
import { profilesWithPin } from "./familyPins";
import { familyProfiles, findFamily, fold, isUniqueViolation, jellyfinUserMap, type FamilyRow } from "./familyStore";

/**
 * Les familles COMPOSÉES PAR L'ADMINISTRATION (1.50.0, `family.adminFamilies` — contrat :
 * `family/familyAdmin.ts`) : les voir toutes, en composer une — les comptes, le propriétaire, les
 * rôles —, la dissoudre. La route n'admet qu'un administrateur en session PERSONNELLE.
 *
 * Aucune invitation : placé par l'administration, un compte est membre aussitôt. UNE famille par
 * compte : l'unicité de `family_members.userId` tranche, et une création refusée ne laisse RIEN
 * (les lignes déjà écrites sont retirées). Le droit de compte « fonder une famille » n'est pas
 * exigé du propriétaire choisi — l'administration décide ; ses interrupteurs et sa limite de
 * profils restent maîtres. Les retouches d'une famille existante : `familyAdminMembers.ts`.
 */

/** Un refus qui nomme le compte en cause — les routes de l'administration seulement. */
export function adminRefusal(code: FamilyErrorCode, message: string, userId?: string): FamilyFailure {
  return new FamilyFailure(code, message, userId ? { userId } : {});
}

export function familyNotFound(): FamilyFailure {
  return new FamilyFailure("family.not_found", "Famille introuvable");
}

/** Les comptes de Jellyfin, ou le refus si Jellyfin se tait. */
export async function requireJellyfinUsers(): Promise<CachedJellyfinUser[]> {
  const users = await getJellyfinUsers();
  if (!users) throw new FamilyFailure("family.jellyfin_unavailable", "Comptes Jellyfin indisponibles");
  return users;
}

/** Le compte que l'administration place : connu de Jellyfin, actif, ni invité de la Famille ni
 *  compte de démonstration — sinon `family.candidate_invalid`, qui le nomme. */
export async function placeableAccount(users: CachedJellyfinUser[], userId: string): Promise<CachedJellyfinUser> {
  const user = users.find((entry) => fold(entry.id) === fold(userId));
  const invalid = adminRefusal("family.candidate_invalid", "Ce compte ne se place pas dans une famille", user?.id ?? userId);
  if (!user || user.isDisabled) throw invalid;
  if ((await isFamilyGuest(user.id)) || (await isReviewAccount(user.id))) throw invalid;
  return user;
}

/** Une famille, vue par l'administration. */
export async function adminFamilyDto(family: FamilyRow, now: number): Promise<AdminFamilyDto> {
  const users = await jellyfinUserMap();
  const rows = await familyProfiles(family.id);
  const [pins, guestRights, pendingInvitations] = await Promise.all([
    profilesWithPin(rows.map((row) => row.userId).concat(family.ownerUserId)),
    guestRightsOf(rows, family.ownerUserId),
    pendingOf(family, users, now),
  ]);
  return {
    id: family.id,
    owner: { userId: family.ownerUserId, name: users?.get(fold(family.ownerUserId))?.name ?? family.ownerName },
    profiles: profileDtos(family, rows, users, pins, guestRights),
    pendingInvitations,
    createdAt: family.createdAt.toISOString(),
  };
}

export async function adminFamilyById(familyId: string, now: number): Promise<AdminFamilyDto> {
  const family = await findFamily(familyId);
  if (!family) throw familyNotFound();
  return adminFamilyDto(family, now);
}

export async function listAdminFamilies(now: number): Promise<AdminFamiliesDto> {
  const families = await getPrisma().family.findMany({ orderBy: { createdAt: "asc" } });
  const dtos: AdminFamilyDto[] = [];
  for (const family of families) dtos.push(await adminFamilyDto(family, now));
  return {
    v: FAMILY_CONTRACT_VERSION,
    switches: getFamilySwitches(),
    families: dtos,
    limits: { maxProfiles: getFamilyProfilesLimit(), maxGuests: FAMILY_MAX_GUESTS },
  };
}

interface PlacedMember {
  user: CachedJellyfinUser;
  parent: boolean;
  createGuests: boolean;
}

function alreadyInFamily(userId: string): FamilyFailure {
  return adminRefusal("family.already_in_family", "Ce compte est déjà dans une famille : une seule par compte", userId);
}

/** Les lignes de la famille, le propriétaire d'abord (l'unicité refuse avant que rien d'autre ne
 *  soit écrit) ; au moindre refus, tout ce qui vient d'être écrit est retiré. */
async function writeFamily(familyId: string, owner: CachedJellyfinUser, members: PlacedMember[]): Promise<void> {
  const prisma = getPrisma();
  let current = owner.id;
  try {
    await prisma.familyMember.create({ data: { familyId, userId: owner.id, kind: "owner", displayName: owner.name.slice(0, 100) } });
    await prisma.family.create({ data: { id: familyId, ownerUserId: owner.id, ownerName: owner.name } });
    for (const member of members) {
      current = member.user.id;
      await prisma.familyMember.create({
        data: {
          familyId,
          userId: member.user.id,
          kind: "member",
          displayName: member.user.name.slice(0, 100),
          isParent: member.parent,
          canCreateGuests: member.createGuests,
        },
      });
    }
  } catch (error) {
    await prisma.familyMember.deleteMany({ where: { familyId } });
    await prisma.family.deleteMany({ where: { id: familyId } });
    if (isUniqueViolation(error)) throw alreadyInFamily(current);
    throw error;
  }
}

export async function adminCreateFamily(admin: Actor, body: AdminCreateFamilyBody, now: number): Promise<AdminFamilyDto> {
  requireFamilies();
  if (body.members.some((member) => member.createGuests === true)) requireGuests();
  const users = await requireJellyfinUsers();
  const owner = await placeableAccount(users, body.ownerUserId);
  const seen = new Set([fold(owner.id)]);
  const members: PlacedMember[] = [];
  for (const input of body.members) {
    const user = await placeableAccount(users, input.userId);
    // Le propriétaire répété, ou un compte listé deux fois.
    if (seen.has(fold(user.id))) throw adminRefusal("family.candidate_invalid", "Compte listé deux fois", user.id);
    seen.add(fold(user.id));
    members.push({ user, parent: input.role === "parent", createGuests: input.createGuests === true });
  }
  if (1 + members.length > getFamilyProfilesLimit()) throw new FamilyFailure("family.full", "Trop de profils pour une famille");
  const accounts = [owner, ...members.map((member) => member.user)];
  // Le refus clair d'abord (il nomme le compte) ; l'unicité de la base tranche une course.
  const taken = await getPrisma().familyMember.findMany({ where: { userId: { in: accounts.map((user) => user.id) } }, select: { userId: true } });
  const first = accounts.find((user) => taken.some((row) => fold(row.userId) === fold(user.id)));
  if (first) throw alreadyInFamily(first.id);

  const familyId = randomUUID().replace(/-/g, "");
  await withFamilyLock(owner.id, () => writeFamily(familyId, owner, members));
  // Entrés dans une famille, ils n'en rejoindront pas d'autre : leurs invitations reçues sont closes.
  for (const user of accounts) await closeIncomingInvitations(user.id, now);
  familyUpdate(accounts.map((user) => user.id), "family");
  console.log(`[family] ${admin.username} → famille ${familyId} composée : 1 propriétaire, ${members.length} membre(s)`);
  return adminFamilyById(familyId, now);
}

export async function adminDissolveFamily(admin: Actor, familyId: string, now: number): Promise<{ dissolved: true }> {
  const family = await findFamily(familyId);
  if (!family) throw familyNotFound();
  const members = await dissolveFamilyAsAdmin(family, now);
  console.log(`[family] ${admin.username} → famille ${family.id} dissoute : ${members} membre(s) sorti(s)`);
  return { dissolved: true };
}
