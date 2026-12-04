/**
 * Un serveur qui NE DÉCLARE PAS `family.adminFamilies` (version d'avant la 1.50.0) : les sept
 * routes n'existent pas — 404 `not_available` avant toute garde, pour l'administrateur comme pour
 * quiconque —, la configuration ne porte pas la clé, et le reste de l'administration de la
 * Famille répond comme avant. Aucune erreur : la fonction est absente.
 */

import type { FastifyInstance } from "fastify";
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => {
  process.env.TENTACLE_SERVER_VERSION = "1.49.0";
  return {
    state: null as null | import("./familyMocks").HarnessState,
    fetch: null as null | ((input: string | URL, init?: RequestInit) => Promise<Response>),
  };
});
vi.mock("../src/services/configStore", async () => (await import("./familyMocks")).configStoreMock(() => h.state!));
vi.mock("../src/services/db", async () => (await import("./familyMocks")).dbMock(() => h.state!));
vi.mock("../src/services/wsManager", async () => (await import("./familyMocks")).wsManagerMock(() => h.state!));
vi.mock("../src/services/pushService", async () => (await import("./familyMocks")).pushServiceMock(() => h.state!));
vi.mock("../src/services/deviceSessions/deviceAuth", async () => (await import("./familyMocks")).deviceAuthMock());
vi.mock("../src/services/deviceSessions/gateway", async () => (await import("./familyMocks")).gatewayMock());

import { freshState } from "./familyMocks";
import { fakeJellyfinUsersFetch } from "./fakeJellyfinUsers";
import { IDS, buildFamilyApp, bearer, resetCaches, seedUsers } from "./familyHarness";
import { declaredServerCapabilities, isCapabilityDeclared, resetDeclaredCapabilitiesForTests } from "../src/serverCapabilities/declaredCapabilities";

let app: FastifyInstance;
let tokens: ReturnType<typeof seedUsers>;

beforeAll(async () => {
  resetDeclaredCapabilitiesForTests();
  vi.stubGlobal("fetch", (input: string | URL, init?: RequestInit) => h.fetch!(input, init));
  app = await buildFamilyApp();
});
afterAll(async () => {
  await app.close();
  vi.unstubAllGlobals();
  delete process.env.TENTACLE_SERVER_VERSION;
  resetDeclaredCapabilitiesForTests();
});
beforeEach(() => {
  h.state = freshState();
  h.fetch = fakeJellyfinUsersFetch(h.state.jf);
  resetCaches();
  tokens = seedUsers(h.state);
});

const FAMILIES = "/api/admin/family/families";

describe("serveur d'avant : les familles de l'administration sont absentes, sans erreur", () => {
  it("ne déclare pas la capacité", () => {
    expect(isCapabilityDeclared("family.adminFamilies")).toBe(false);
    expect(declaredServerCapabilities()).not.toContain("family.adminFamilies");
    expect(declaredServerCapabilities("1.50.0")).toContain("family.adminFamilies");
  });

  it("chaque route répond 404 `not_available`, à l'administrateur comme sans jeton, et n'écrit rien", async () => {
    const calls: Array<["GET" | "POST" | "PUT" | "DELETE", string, unknown?]> = [
      ["GET", FAMILIES],
      ["GET", `${FAMILIES}/candidates`],
      ["POST", FAMILIES, { ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }] }],
      ["DELETE", `${FAMILIES}/abc`],
      ["PUT", `${FAMILIES}/abc/owner`, { userId: IDS.hugo }],
      ["POST", `${FAMILIES}/abc/members`, { userId: IDS.hugo }],
      ["PUT", `${FAMILIES}/abc/members/${IDS.hugo}`, { role: "parent" }],
      ["DELETE", `${FAMILIES}/abc/members/${IDS.hugo}`],
    ];
    for (const [method, url, payload] of calls) {
      for (const headers of [bearer(tokens.damien), {}]) {
        const res = await app.inject({ method, url, headers, ...(payload !== undefined && { payload: payload as object }) });
        expect([method, url, res.statusCode, res.json()]).toEqual([method, url, 404, { error: "not_available" }]);
      }
    }
    expect(h.state!.db.data.family).toHaveLength(0);
    expect(h.state!.db.data.familyMember).toHaveLength(0);
  });

  it("l'administration de la Famille d'avant répond toujours", async () => {
    const res = await app.inject({ method: "GET", url: "/api/admin/family", headers: bearer(tokens.damien) });
    expect(res.statusCode).toBe(200);
    expect(res.json()).toMatchObject({ families: true, guests: true });
  });
});
