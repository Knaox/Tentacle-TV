import { getPrisma } from "../db";
import type {
  AdminFamilyCandidateDto,
  AdminFamilyDto,
  AdminFamilyMemberInput,
  AdminSetFamilyMemberBody,
  FamilyRole,
} from "../../family/familyContract";
import { capacityError } from "../../family/familyRules";
import { normalizeSearch } from "../../utils/textSearch";
import { getFamilyProfilesLimit, isReviewAccount, requireFamilies, requireGuests } from "./familyConfig";
import { FamilyFailure } from "./familyErrors";
import { adminFamilyById, adminRefusal, familyNotFound, placeableAccount, requireJellyfinUsers } from "./familyAdminFamilies";
import { familyGuestOwners } from "./familyGuestMarkers";
import { type Actor, closeIncomingInvitations } from "./familyInvitations";
import { withFamilyLock } from "./familyLock";
import { detachMember } from "./familyMembers";
import { familyUpdate, notifyFamily } from "./familyNotify";
import { familyCounts, familyProfiles, findFamily, fold, isUniqueViolation, type FamilyRow, type MemberRow } from "./familyStore";
import { readMemberParental } from "./memberParentalStore";

/**
 * Les retouches d'une famille par l'ADMINISTRATION (1.50.0, `family.adminFamilies`) : les comptes
 * qu'elle peut placer, un membre de plus, le rôle et le droit d'un membre, un membre retiré. Les
 * invités, les codes PIN, les photos, le contrôle parental et les invitations envoyées de la
 * famille ne bougent pas. Retirer un membre ne touche JAMAIS son compte Jellyfin, et les invités
 * qu'il a créés restent. Le PROPRIÉTAIRE ne se règle ni ne se retire ici
 * (`family.owner_must_dissolve`) : il se choisit à la création.
 */

const CANDIDATE_LIMIT = 200;

/** Les comptes du serveur que l'administration peut placer, affinés par la saisie (accents et
 *  casse indifférents) : les libres d'abord, puis par nom. Jamais un invité de la Famille, un
 *  compte désactivé ni le compte de démonstration. */
export async function adminFamilyCandidates(query: string): Promise<AdminFamilyCandidateDto[]> {
  const users = await requireJellyfinUsers();
  const prisma = getPrisma();
  const [persons, families, guests] = await Promise.all([
    prisma.familyMember.findMany({ where: { kind: { in: ["owner", "member"] } }, select: { userId: true, familyId: true, kind: true } }),
    prisma.family.findMany({ select: { id: true, ownerUserId: true, ownerName: true } }),
    familyGuestOwners(),
  ]);
  const ownerNames = new Map(
    families.map((family) => [family.id, users.find((user) => fold(user.id) === fold(family.ownerUserId))?.name ?? family.ownerName]),
  );
  const placed = new Map(persons.map((row) => [fold(row.userId), row]));
  const wanted = normalizeSearch(query);
  const candidates: AdminFamilyCandidateDto[] = [];
  for (const user of users) {
    if (user.isDisabled || guests.has(fold(user.id)) || (await isReviewAccount(user.id))) continue;
    if (wanted.length > 0 && !normalizeSearch(user.name).includes(wanted)) continue;
    const row = placed.get(fold(user.id));
    const role: FamilyRole = row?.kind === "owner" ? "owner" : "member";
    candidates.push({
      userId: user.id,
      name: user.name,
      imageTag: user.imageTag,
      isAdministrator: user.isAdministrator,
      family: row ? { id: row.familyId, role, ownerName: ownerNames.get(row.familyId) ?? "" } : null,
    });
  }
  return candidates
    .sort((a, b) => Number(a.family !== null) - Number(b.family !== null) || a.name.localeCompare(b.name))
    .slice(0, CANDIDATE_LIMIT);
}

async function familyOrRefuse(familyId: string): Promise<FamilyRow> {
  const family = await findFamily(familyId);
  if (!family) throw familyNotFound();
  return family;
}

/** La ligne d'un MEMBRE de cette famille — le propriétaire : `owner_must_dissolve` ; un invité,
 *  un compte d'ailleurs : `not_found`. */
async function memberRow(family: FamilyRow, userId: string): Promise<MemberRow> {
  if (fold(userId) === fold(family.ownerUserId)) {
    throw new FamilyFailure("family.owner_must_dissolve", "Le propriétaire ne se règle ni ne se retire : dissoudre la famille");
  }
  const row = (await familyProfiles(family.id)).find((entry) => fold(entry.userId) === fold(userId));
  if (!row || row.kind !== "member") throw new FamilyFailure("family.not_found", "Ce compte n'est pas un membre de cette famille");
  return row;
}

export async function adminAddFamilyMember(admin: Actor, familyId: string, input: AdminFamilyMemberInput, now: number): Promise<AdminFamilyDto> {
  requireFamilies();
  if (input.createGuests === true) requireGuests();
  const family = await familyOrRefuse(familyId);
  const user = await placeableAccount(await requireJellyfinUsers(), input.userId);
  const prisma = getPrisma();
  await withFamilyLock(family.ownerUserId, async () => {
    const existing = await prisma.familyMember.findUnique({ where: { userId: user.id } });
    if (existing) {
      throw existing.familyId === family.id
        ? adminRefusal("family.already_member", "Déjà dans cette famille", user.id)
        : adminRefusal("family.already_in_family", "Ce compte est déjà dans une famille : une seule par compte", user.id);
    }
    // Sa propre invitation en attente lui réservait déjà sa place : elle ne compte pas deux fois.
    const counts = await familyCounts(family.id, now);
    const own = await prisma.familyInvitation.count({
      where: { familyId: family.id, inviteeUserId: user.id, status: "pending", expiresAt: { gt: new Date(now) } },
    });
    const full = capacityError("member", { ...counts, pendingInvitations: Math.max(0, counts.pendingInvitations - own) }, getFamilyProfilesLimit());
    if (full) throw new FamilyFailure(full, "Famille complète");
    try {
      await prisma.familyMember.create({
        data: {
          familyId: family.id,
          userId: user.id,
          kind: "member",
          displayName: user.name.slice(0, 100),
          isParent: input.role === "parent",
          canCreateGuests: input.createGuests === true,
        },
      });
    } catch (error) {
      if (isUniqueViolation(error)) throw adminRefusal("family.already_in_family", "Ce compte est déjà dans une famille", user.id);
      throw error;
    }
  });
  // Ses invitations reçues (celle de cette famille comprise) sont closes ; la famille relit.
  await closeIncomingInvitations(user.id, now);
  await notifyFamily(family.id);
  console.log(`[family] ${admin.username} → un membre placé dans la famille ${family.id}`);
  return adminFamilyById(family.id, now);
}

export async function adminSetFamilyMember(
  admin: Actor,
  familyId: string,
  userId: string,
  patch: AdminSetFamilyMemberBody,
  now: number,
): Promise<AdminFamilyDto> {
  // Profils invités coupés : le droit d'en créer ne se donne pas (le retirer, si).
  if (patch.createGuests === true) requireGuests();
  const family = await familyOrRefuse(familyId);
  await withFamilyLock(family.ownerUserId, async () => {
    const row = await memberRow(family, userId);
    const parent = patch.role === undefined ? row.isParent === true : patch.role === "parent";
    if (parent && row.isParent !== true && (await readMemberParental(row.userId))?.controls) {
      throw adminRefusal("family.member_parental_refused", "Un membre sous contrôle parental ne devient pas parent", row.userId);
    }
    const data = {
      ...(patch.role !== undefined && { isParent: parent }),
      ...(patch.createGuests !== undefined && { canCreateGuests: patch.createGuests }),
    };
    if (Object.keys(data).length > 0) await getPrisma().familyMember.update({ where: { id: row.id }, data });
  });
  await notifyFamily(family.id);
  console.log(`[family] ${admin.username} → rôle ou droit d'un membre réglé dans la famille ${family.id}`);
  return adminFamilyById(family.id, now);
}

export async function adminRemoveFamilyMember(admin: Actor, familyId: string, userId: string, now: number): Promise<AdminFamilyDto> {
  const family = await familyOrRefuse(familyId);
  const row = await memberRow(family, userId);
  // Comme un retrait par le propriétaire : sa ligne part, ses liens de TV tombent des deux côtés,
  // son contrôle parental de membre est rendu. Sans cloche (elle dirait « le propriétaire »).
  const persons = await detachMember(family, row.userId, "removed");
  familyUpdate(persons, "family");
  console.log(`[family] ${admin.username} → un membre retiré de la famille ${family.id}`);
  return adminFamilyById(family.id, now);
}
