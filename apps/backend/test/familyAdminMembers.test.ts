/**
 * Retoucher une famille depuis l'ADMINISTRATION (1.50.0, `family.adminFamilies`), par les vraies
 * routes : un membre de plus (sans invitation), son rôle et son droit, un membre retiré, la
 * famille dissoute. Ce qui existe reste : invités, codes PIN, invitations envoyées ; le compte
 * Jellyfin d'un membre retiré n'est jamais touché. Le propriétaire ne se règle ni ne se retire.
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
const add = (body: unknown, id = familyId) => send("POST", `${FAMILIES}/${id}/members`, tokens.damien, body);
const set = (userId: string, body: unknown, id = familyId) => send("PUT", `${FAMILIES}/${id}/members/${userId}`, tokens.damien, body);
const remove = (userId: string, id = familyId) => send("DELETE", `${FAMILIES}/${id}/members/${userId}`, tokens.damien);
const dissolve = (id = familyId) => send("DELETE", `${FAMILIES}/${id}`, tokens.damien);
const overview = async (token: string) => (await send("GET", "/api/family", token)).json();
const rows = (table: string) => h.state!.db.data[table];
const profile = (family: { profiles: Array<Record<string, unknown>> }, userId: string) => family.profiles.find((entry) => entry.userId === userId);

describe("un membre de plus, sans invitation", () => {
  it("membre aussitôt, avec le rôle et le droit donnés", async () => {
    const res = await add({ userId: IDS.cache, role: "parent", createGuests: true });
    expect(res.statusCode).toBe(200);
    expect(profile(res.json(), IDS.cache)).toMatchObject({ kind: "member", parent: true, rights: { createGuests: true } });
    expect(rows("familyInvitation")).toHaveLength(0);
    expect((await overview(tokens.cache)).family).toMatchObject({ id: familyId, role: "member", parent: true });
  });

  it("déjà dans CETTE famille, déjà dans une autre, compte qui ne se place pas, famille inconnue", async () => {
    expect((await add({ userId: IDS.hugo })).json()).toMatchObject({ code: "family.already_member", userId: IDS.hugo });
    expect((await add({ userId: IDS.lea })).json()).toMatchObject({ code: "family.already_member", userId: IDS.lea });
    const other = (await send("POST", FAMILIES, tokens.damien, { ownerUserId: IDS.cache, members: [] })).json().id as string;
    expect((await add({ userId: IDS.hugo }, other)).json()).toMatchObject({ code: "family.already_in_family", userId: IDS.hugo });
    expect((await add({ userId: IDS.coupe })).json()).toMatchObject({ code: "family.candidate_invalid", userId: IDS.coupe });
    expect((await add({ userId: IDS.damien }, "inconnue")).json().code).toBe("family.not_found");
    expect((await add({ role: "parent" })).json().code).toBe("family.invalid_input");
    expect(rows("familyMember")).toHaveLength(3);
  });

  it("la limite de profils vaut ; l'invitation en attente du compte placé ne compte pas deux fois, et se clôt", async () => {
    const id = (await send("POST", "/api/family/invitations", tokens.lea, { userId: IDS.cache })).json().id as string;
    await send("PUT", "/api/admin/family", tokens.damien, { maxProfiles: 3 });
    // Léa, Hugo et la place réservée à Caché : complète pour Damien…
    expect((await add({ userId: IDS.damien })).json().code).toBe("family.full");
    // … mais Caché prend la place que son invitation lui gardait.
    expect((await add({ userId: IDS.cache })).statusCode).toBe(200);
    expect(rows("familyInvitation").find((row) => row.id === id)?.status).toBe("cancelled");
    expect(rows("notification").filter((row) => row.type === "family_invite")).toHaveLength(0);
  });

  it("« Familles » coupé : on ne place plus personne — mais on retire et on dissout encore", async () => {
    await send("PUT", "/api/admin/family", tokens.damien, { families: false });
    expect((await add({ userId: IDS.cache })).json().code).toBe("family.disabled");
    expect((await remove(IDS.hugo)).statusCode).toBe(200);
    expect((await dissolve()).json()).toEqual({ dissolved: true });
  });
});

describe("le rôle et le droit d'un membre", () => {
  it("parent, puis membre ; « peut créer des invités » — seuls les champs présents changent", async () => {
    expect(profile((await set(IDS.hugo, { role: "parent" })).json(), IDS.hugo)).toMatchObject({ parent: true, rights: { createGuests: false } });
    expect(profile((await set(IDS.hugo, { createGuests: true })).json(), IDS.hugo)).toMatchObject({ parent: true, rights: { createGuests: true } });
    expect(profile((await set(IDS.hugo, { role: "member" })).json(), IDS.hugo)).toMatchObject({ parent: false, rights: { createGuests: true } });
    expect((await overview(tokens.hugo)).family).toMatchObject({ parent: false, rights: { createGuests: true } });
  });

  it("jamais parent sous contrôle parental ; le droit de créer des invités ne se donne pas, invités coupés", async () => {
    h.restricted.add(IDS.hugo);
    const res = await set(IDS.hugo, { role: "parent" });
    expect(res.statusCode).toBe(409);
    expect(res.json()).toMatchObject({ code: "family.member_parental_refused", userId: IDS.hugo });
    await send("PUT", "/api/admin/family", tokens.damien, { guests: false });
    expect((await set(IDS.hugo, { createGuests: true })).json().code).toBe("family.guests_disabled");
    expect((await set(IDS.hugo, { createGuests: false })).statusCode).toBe(200);
  });

  it("le propriétaire ne se règle pas ici ; un invité, un compte d'ailleurs, une famille inconnue : introuvables", async () => {
    expect((await set(IDS.lea, { role: "parent" })).json().code).toBe("family.owner_must_dissolve");
    expect((await remove(IDS.lea)).json().code).toBe("family.owner_must_dissolve");
    const zoe = (await send("POST", "/api/family/guests", tokens.lea, { name: "Zoé", color: "teal" })).json().userId as string;
    expect((await set(zoe, { role: "parent" })).statusCode).toBe(404);
    expect((await remove(zoe)).json().code).toBe("family.not_found");
    expect((await set(IDS.cache, { role: "parent" })).json().code).toBe("family.not_found");
    expect((await set(IDS.hugo, { role: "parent" }, "inconnue")).json().code).toBe("family.not_found");
    expect((await set(IDS.hugo, { role: "chef" })).json().code).toBe("family.invalid_input");
  });
});

describe("ce qui existe reste", () => {
  it("retirer un membre : son compte Jellyfin intact, ses invités gardés, les codes PIN des autres aussi", async () => {
    await set(IDS.hugo, { createGuests: true });
    const noe = (await send("POST", "/api/family/guests", tokens.hugo, { name: "Noé", color: "blue" })).json().userId as string;
    await send("PUT", "/api/family/pin", tokens.lea, { pin: "4821" });
    await send("PUT", `/api/family/guests/${noe}/pin`, tokens.lea, { pin: "1357" });
    const pending = (await send("POST", "/api/family/invitations", tokens.lea, { userId: IDS.cache })).json().id as string;

    const res = await remove(IDS.hugo);
    expect(res.statusCode).toBe(200);
    const family = res.json();
    expect(profile(family, IDS.hugo)).toBeUndefined();
    expect(profile(family, noe)).toMatchObject({ kind: "guest", hasPin: true, createdBy: IDS.hugo });
    expect(profile(family, IDS.lea)).toMatchObject({ kind: "owner", hasPin: true });
    expect(family.pendingInvitations.map((entry: { id: string }) => entry.id)).toEqual([pending]);
    expect(h.state!.jf.users.has(IDS.hugo)).toBe(true);
    expect(h.state!.jf.users.has(noe)).toBe(true);
    expect((await overview(tokens.hugo)).family).toBeNull();
    // Aucune cloche au nom du propriétaire : c'est l'administration qui a retiré.
    expect(rows("notification").filter((row) => row.type === "family_member_removed")).toHaveLength(0);
    // Libre, il se place ailleurs.
    expect((await send("POST", FAMILIES, tokens.damien, { ownerUserId: IDS.hugo, members: [] })).statusCode).toBe(200);
  });

  it("ajouter ou régler un membre ne touche ni les invités, ni les PIN, ni les invitations envoyées", async () => {
    const zoe = (await send("POST", "/api/family/guests", tokens.lea, { name: "Zoé", color: "teal" })).json().userId as string;
    await send("PUT", "/api/family/pin", tokens.hugo, { pin: "2468" });
    const pins = JSON.stringify(rows("profilePin"));
    const family = (await add({ userId: IDS.cache })).json();
    await set(IDS.hugo, { role: "parent" });
    expect(profile(family, zoe)).toMatchObject({ kind: "guest" });
    expect(profile(family, IDS.hugo)).toMatchObject({ hasPin: true });
    expect(JSON.stringify(rows("profilePin"))).toBe(pins);
    expect(h.state!.jf.users.has(zoe)).toBe(true);
  });

  it("dissoudre : membres sortis, invités au journal des suppressions, sans cloche ; inconnue : 404", async () => {
    const zoe = (await send("POST", "/api/family/guests", tokens.lea, { name: "Zoé", color: "teal" })).json().userId as string;
    expect((await dissolve("inconnue")).json().code).toBe("family.not_found");
    expect((await dissolve()).json()).toEqual({ dissolved: true });
    expect(rows("family")).toHaveLength(0);
    expect(rows("familyMember")).toHaveLength(0);
    expect((await overview(tokens.lea)).family).toBeNull();
    expect((await overview(tokens.hugo)).family).toBeNull();
    expect(h.state!.jf.users.has(zoe)).toBe(false);
    expect(h.state!.jf.users.has(IDS.hugo)).toBe(true);
    expect(rows("notification").filter((row) => row.type === "family_dissolved")).toHaveLength(0);
    expect((await send("GET", FAMILIES, tokens.damien)).json().families).toEqual([]);
  });
});
