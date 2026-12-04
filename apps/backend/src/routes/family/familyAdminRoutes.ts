import type { FastifyInstance } from "fastify";
import { adminCreateFamily, adminDissolveFamily, listAdminFamilies } from "../../services/family/familyAdminFamilies";
import { adminSetFamilyOwner } from "../../services/family/familyAdminOwner";
import {
  adminAddFamilyMember,
  adminFamilyCandidates,
  adminRemoveFamilyMember,
  adminSetFamilyMember,
} from "../../services/family/familyAdminMembers";
import {
  adminCreateFamilyBodySchema,
  adminFamilyMemberBodySchema,
  adminSetFamilyMemberBodySchema,
  adminSetFamilyOwnerBodySchema,
  candidatesQuerySchema,
  familyIdSchema,
  userIdSchema,
} from "../../services/family/familySchemas";
import { actorOf, registerFamilyRoute, type FamilyRouteOptions } from "./familyRouting";

/**
 * Les familles composées par l'administration (1.50.0, capacité `family.adminFamilies`), sous
 * `/api/admin/family/families` : un administrateur en session PERSONNELLE (appelant `admin` de
 * `FAMILY_ROUTES` — jamais une TV, un profil ni « voir en tant que »). Un serveur qui ne déclare
 * pas la capacité n'a pas ces routes (404 `not_available`, avant toute garde).
 */

const GATED: FamilyRouteOptions = { capability: "family.adminFamilies" };

function param(params: unknown, key: string): unknown {
  return (params as Record<string, unknown> | undefined)?.[key];
}

export function registerAdminFamilies(app: FastifyInstance): void {
  registerFamilyRoute(app, "adminFamilies", async (_request, _actor, now) => listAdminFamilies(now), GATED);

  registerFamilyRoute(
    app,
    "adminFamilyCandidates",
    async (request) => adminFamilyCandidates(candidatesQuerySchema.parse(request.query ?? {}).q ?? ""),
    GATED,
  );

  registerFamilyRoute(
    app,
    "adminCreateFamily",
    async (request, actor, now) => adminCreateFamily(actorOf(actor), adminCreateFamilyBodySchema.parse(request.body), now),
    GATED,
  );

  registerFamilyRoute(
    app,
    "adminDissolveFamily",
    async (request, actor, now) => adminDissolveFamily(actorOf(actor), familyIdSchema.parse(param(request.params, "familyId")), now),
    GATED,
  );

  registerFamilyRoute(
    app,
    "adminSetFamilyOwner",
    async (request, actor, now) =>
      adminSetFamilyOwner(
        actorOf(actor),
        familyIdSchema.parse(param(request.params, "familyId")),
        adminSetFamilyOwnerBodySchema.parse(request.body),
        now,
      ),
    GATED,
  );

  registerFamilyRoute(
    app,
    "adminAddFamilyMember",
    async (request, actor, now) =>
      adminAddFamilyMember(
        actorOf(actor),
        familyIdSchema.parse(param(request.params, "familyId")),
        adminFamilyMemberBodySchema.parse(request.body),
        now,
      ),
    GATED,
  );

  registerFamilyRoute(
    app,
    "adminSetFamilyMember",
    async (request, actor, now) =>
      adminSetFamilyMember(
        actorOf(actor),
        familyIdSchema.parse(param(request.params, "familyId")),
        userIdSchema.parse(param(request.params, "userId")),
        adminSetFamilyMemberBodySchema.parse(request.body ?? {}),
        now,
      ),
    GATED,
  );

  registerFamilyRoute(
    app,
    "adminRemoveFamilyMember",
    async (request, actor, now) =>
      adminRemoveFamilyMember(
        actorOf(actor),
        familyIdSchema.parse(param(request.params, "familyId")),
        userIdSchema.parse(param(request.params, "userId")),
        now,
      ),
    GATED,
  );
}
