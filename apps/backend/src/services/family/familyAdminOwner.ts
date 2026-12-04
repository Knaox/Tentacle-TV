import { getPrisma } from "../db";
import type { AdminFamilyDto, AdminSetFamilyOwnerBody } from "../../family/familyContract";
import { FamilyFailure } from "./familyErrors";
import { adminFamilyById, adminRefusal, familyNotFound } from "./familyAdminFamilies";
import type { Actor } from "./familyInvitations";
import { withFamilyLock } from "./familyLock";
import { notifyFamily } from "./familyNotify";
import { familyProfiles, findFamily, fold, jellyfinUserMap } from "./familyStore";
import { readMemberParental } from "./memberParentalStore";

/**
 * L'ADMINISTRATION change le propriétaire d'une famille (ajout du 04/12, `family.adminFamilies`) : un
 * MEMBRE de la famille le devient, l'ancien propriétaire y reste, membre (ou parent). Rien ne se
 * perd en route :
 * - les invités que l'ancien propriétaire avait créés restent LES SIENS — une ligne d'avant la v2
 *   n'a pas de créateur (`createdBy` null vaut « le propriétaire ») : elle le reçoit explicitement
 *   AVANT le transfert, sinon le plafond Jellyfin et la gestion de ces invités changeraient de main ;
 * - les invitations encore en attente passent au nouveau propriétaire (lui seul les annule) ;
 * - jamais un membre sous contrôle parental (le propriétaire n'en a pas) : `member_parental_refused`.
 * Le tout sous les verrous des DEUX comptes : un geste concurrent de l'un ou de l'autre attend.
 */
export async function adminSetFamilyOwner(admin: Actor, familyId: string, body: AdminSetFamilyOwnerBody, now: number): Promise<AdminFamilyDto> {
  const family = await findFamily(familyId);
  if (!family) throw familyNotFound();
  // Déjà propriétaire : rien à faire (et jamais deux fois le même verrou, qui s'attendrait lui-même).
  if (fold(body.userId) === fold(family.ownerUserId)) return adminFamilyById(family.id, now);
  const users = await jellyfinUserMap();
  const prisma = getPrisma();
  // Les deux verrous dans un ordre FIXE : deux transferts croisés ne s'attendent pas l'un l'autre.
  const [first, second] = [family.ownerUserId, body.userId].sort((a, b) => fold(a).localeCompare(fold(b)));
  await withFamilyLock(first, () =>
    withFamilyLock(second, async () => {
      const current = await findFamily(familyId);
      if (!current) throw familyNotFound();
      const rows = await familyProfiles(current.id);
      const next = rows.find((row) => fold(row.userId) === fold(body.userId));
      if (fold(body.userId) === fold(current.ownerUserId)) return;
      if (!next || next.kind !== "member") throw new FamilyFailure("family.not_found", "Ce compte n'est pas un membre de cette famille");
      if ((await readMemberParental(next.userId))?.controls) {
        throw adminRefusal("family.member_parental_refused", "Un membre sous contrôle parental ne devient pas propriétaire", next.userId);
      }
      const formerRow = rows.find((row) => row.kind === "owner");
      const nextName = users?.get(fold(next.userId))?.name ?? next.displayName;
      // Les invités sans créateur écrit appartenaient implicitement au propriétaire : on l'écrit.
      await prisma.familyMember.updateMany({ where: { familyId: current.id, kind: "guest", createdBy: null }, data: { createdBy: current.ownerUserId } });
      await prisma.familyMember.update({ where: { id: next.id }, data: { kind: "owner", isParent: false, canCreateGuests: false } });
      if (formerRow) {
        await prisma.familyMember.update({
          where: { id: formerRow.id },
          data: { kind: "member", isParent: body.formerOwnerRole === "parent", canCreateGuests: false },
        });
      }
      await prisma.family.update({ where: { id: current.id }, data: { ownerUserId: next.userId, ownerName: nextName } });
      await prisma.familyInvitation.updateMany({
        where: { familyId: current.id, status: "pending" },
        data: { ownerUserId: next.userId },
      });
    }),
  );
  await notifyFamily(family.id);
  console.log(`[family] ${admin.username} → propriétaire changé dans la famille ${family.id}`);
  return adminFamilyById(family.id, now);
}
