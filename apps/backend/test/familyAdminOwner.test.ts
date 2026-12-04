/**
 * CHANGER LE PROPRIÉTAIRE d'une famille depuis l'administration (ajout du 04/12, `family.adminFamilies`),
 * par les vraies routes : un membre le devient, l'ancien reste membre ou parent, ses invités restent les
 * siens (lignes d'avant la v2 comprises), les invitations en attente passent au nouveau ; jamais un
 * membre sous contrôle parental, un invité, un compte d'ailleurs.
 */

import type { FastifyInstance } from "fastify";
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => {
  process.env.TENTACLE_SERVER_VERSION = "1.50.0";
  return {
    state: null as null | import("./familyMocks").HarnessState,
    fetch: null as null | ((input: string | URL, init?: RequestInit) => Promise<Response>),
    /** Les membres sous contrôle parental de la famille (lu par `readMemberParental`). */
    restricted: new Set<string>(),
  };
});
vi.mock("../src/services/configStore", async () => (await import("./familyMocks")).configStoreMock(() => h.state!));
vi.mock("../src/services/db", async () => (await import("./familyMocks")).dbMock(() => h.state!));
vi.mock("../src/services/wsManager", async () => (await import("./familyMocks")).wsManagerMock(() => h.state!));
vi.mock("../src/services/pushService", async () => (await import("./familyMocks")).pushServiceMock(() => h.state!));
vi.mock("../src/services/deviceSessions/deviceAuth", async () => (await import("./familyMocks")).deviceAuthMock());
vi.mock("../src/services/deviceSessions/gateway", async () => (await import("./familyMocks")).gatewayMock());
vi.mock("../src/services/family/memberParentalStore", async (original) => {
  const real = await original<typeof import("../src/services/family/memberParentalStore")>();
  return {
    ...real,
    readMemberParental: async (userId: string) => (h.restricted.has(userId) ? { userId, controls: { maxRating: 12 } } : real.readMemberParental(userId)),
  };
});

import { freshState } from "./familyMocks";
import { fakeJellyfinUsersFetch } from "./fakeJellyfinUsers";
import { IDS, buildFamilyApp, bearer, resetCaches, seedUsers } from "./familyHarness";

let app: FastifyInstance;
let tokens: ReturnType<typeof seedUsers>;
let familyId: string;

beforeAll(async () => {
  vi.stubGlobal("fetch", (input: string | URL, init?: RequestInit) => h.fetch!(input, init));
  app = await buildFamilyApp();
});
afterAll(async () => {
  await app.close();
  vi.unstubAllGlobals();
  delete process.env.TENTACLE_SERVER_VERSION;
});
beforeEach(async () => {
  h.state = freshState();
  h.restricted.clear();
  h.fetch = fakeJellyfinUsersFetch(h.state.jf);
  resetCaches();
  tokens = seedUsers(h.state);
  // La famille de Léa, composée par l'administration : Hugo membre.
  familyId = (await send("POST", FAMILIES, tokens.damien, { ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }] })).json().id;
});

type Method = "GET" | "POST" | "PUT" | "DELETE";
const FAMILIES = "/api/admin/family/families";
const send = (method: Method, url: string, token: string, payload?: unknown) =>
  app.inject({ method, url, headers: bearer(token), ...(payload !== undefined && { payload: payload as object }) });
const overview = async (token: string) => (await send("GET", "/api/family", token)).json();
const rows = (table: string) => h.state!.db.data[table];
const profile = (family: { profiles: Array<Record<string, unknown>> }, userId: string) => family.profiles.find((entry) => entry.userId === userId);

const setOwner = (body: unknown, id = familyId) => send("PUT", `${FAMILIES}/${id}/owner`, tokens.damien, body);

describe("changer le propriétaire", () => {
  it("un membre le devient ; l'ancien reste membre, ou parent ; chacun relit sa famille", async () => {
    const res = await setOwner({ userId: IDS.hugo, formerOwnerRole: "parent" });
    expect(res.statusCode).toBe(200);
    const family = res.json();
    expect(family.owner).toEqual({ userId: IDS.hugo, name: "Hugo" });
    expect(family.profiles.map((entry: { userId: string; kind: string }) => [entry.userId, entry.kind])).toEqual([[IDS.hugo, "owner"], [IDS.lea, "member"]]);
    expect(profile(family, IDS.lea)).toMatchObject({ parent: true });
    expect((await overview(tokens.hugo)).family).toMatchObject({ role: "owner", rights: { manageMembers: true } });
    expect((await overview(tokens.lea)).family).toMatchObject({ role: "member", parent: true });
    // Membre simple par défaut.
    expect(profile((await setOwner({ userId: IDS.lea })).json(), IDS.hugo)).toMatchObject({ kind: "member", parent: false });
  });

  it("les invités de l'ancien propriétaire restent les siens — une ligne sans créateur écrit comprise", async () => {
    const zoe = (await send("POST", "/api/family/guests", tokens.lea, { name: "Zoé", color: "teal" })).json().userId as string;
    const old = (await send("POST", "/api/family/guests", tokens.lea, { name: "Noé", color: "blue" })).json().userId as string;
    const row = rows("familyMember").find((entry) => entry.userId === old)!;
    row.createdBy = null; // ligne d'avant la v2 : « créé par le propriétaire »
    const family = (await setOwner({ userId: IDS.hugo })).json();
    expect(profile(family, zoe)).toMatchObject({ createdBy: IDS.lea });
    expect(profile(family, old)).toMatchObject({ createdBy: IDS.lea });
    // Léa, membre, gère toujours SES invités.
    expect((await send("PUT", `/api/family/guests/${old}/pin`, tokens.lea, { pin: "1357" })).statusCode).toBe(200);
  });

  it("les invitations en attente passent au nouveau propriétaire : lui seul les annule", async () => {
    const id = (await send("POST", "/api/family/invitations", tokens.lea, { userId: IDS.cache })).json().id as string;
    await setOwner({ userId: IDS.hugo });
    expect((await send("POST", "/api/family/invitations/cancel", tokens.lea, { id })).json().code).toBe("family.not_owner");
    expect((await send("POST", "/api/family/invitations/cancel", tokens.hugo, { id })).statusCode).toBe(200);
  });

  it("refus : sous contrôle parental, invité, compte d'ailleurs, famille inconnue ; déjà propriétaire : rien ne change", async () => {
    h.restricted.add(IDS.hugo);
    expect((await setOwner({ userId: IDS.hugo })).json()).toMatchObject({ code: "family.member_parental_refused", userId: IDS.hugo });
    h.restricted.clear();
    const zoe = (await send("POST", "/api/family/guests", tokens.lea, { name: "Zoé", color: "teal" })).json().userId as string;
    expect((await setOwner({ userId: zoe })).json().code).toBe("family.not_found");
    expect((await setOwner({ userId: IDS.cache })).json().code).toBe("family.not_found");
    expect((await setOwner({ userId: IDS.hugo }, "inconnue")).json().code).toBe("family.not_found");
    expect((await setOwner({ userId: IDS.hugo, formerOwnerRole: "chef" })).json().code).toBe("family.invalid_input");
    const same = await setOwner({ userId: IDS.lea });
    expect(same.statusCode).toBe(200);
    expect(same.json().owner.userId).toBe(IDS.lea);
    expect(rows("family")[0].ownerUserId).toBe(IDS.lea);
  });
});
