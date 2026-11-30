/**
 * La limite de PROFILS PAR FAMILLE réglée par l'administration (1.50.0, `family.profilesLimit`),
 * par les vraies routes : lue et posée avec les interrupteurs (`/api/admin/family`), bornée
 * (2 à `FAMILY_MAX_PROFILES`), appliquée par le serveur aux trois portes — inviter, créer un invité,
 * accepter une invitation (`family.full`) —, rendue dans l'aperçu (`limits.maxProfiles`). La baisser
 * ne retire personne. Un compte qui n'administre pas ne la change pas.
 */

import type { FastifyInstance } from "fastify";
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => {
  // La capacité arrive avec la 1.50.0 : le serveur de l'essai se dit de cette version.
  process.env.TENTACLE_SERVER_VERSION = "1.50.0";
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
import { IDS, bearer, buildFamilyApp, resetCaches, seedUsers } from "./familyHarness";
import { isCapabilityDeclared } from "../src/serverCapabilities/declaredCapabilities";

let app: FastifyInstance;
let tokens: ReturnType<typeof seedUsers>;

beforeAll(async () => {
  vi.stubGlobal("fetch", (input: string | URL, init?: RequestInit) => h.fetch!(input, init));
  app = await buildFamilyApp();
});
afterAll(async () => {
  await app.close();
  vi.unstubAllGlobals();
  delete process.env.TENTACLE_SERVER_VERSION;
});
beforeEach(() => {
  h.state = freshState();
  h.fetch = fakeJellyfinUsersFetch(h.state.jf);
  resetCaches();
  tokens = seedUsers(h.state);
});

const send = (method: "GET" | "POST" | "PUT", url: string, token: string, payload?: unknown) =>
  app.inject({ method, url, headers: bearer(token), payload: payload as object });
const setLimit = (maxProfiles: unknown, token = tokens.damien) => send("PUT", "/api/admin/family", token, { maxProfiles });
const invite = (userId: string) => send("POST", "/api/family/invitations", tokens.damien, { userId });
const accept = async (id: string, token: string) => send("POST", "/api/family/invitations/accept", token, { id });
const addGuest = (name: string) => send("POST", "/api/family/guests", tokens.damien, { name, color: "teal" });
const overview = async (token = tokens.damien) => (await send("GET", "/api/family", token)).json();
const code = (res: { json: () => { code?: string } }) => res.json().code;

describe("la limite de profils par famille — réglée par l'administration", () => {
  it("ce serveur la déclare, et le défaut est le plafond d'avant", async () => {
    expect(isCapabilityDeclared("family.profilesLimit")).toBe(true);
    expect((await send("GET", "/api/admin/family", tokens.damien)).json()).toMatchObject({ maxProfiles: 6 });
  });

  it("se pose avec les interrupteurs, sans les toucher, et l'aperçu la rend", async () => {
    const before = (await send("GET", "/api/admin/family", tokens.damien)).json();
    const after = (await setLimit(3)).json();
    expect(after).toMatchObject({ maxProfiles: 3, families: before.families, guests: before.guests });
    expect((await overview()).limits).toEqual({ maxProfiles: 3, maxGuests: 3 });
  });

  it("refuse une valeur hors bornes, et un compte qui n'administre pas", async () => {
    expect((await setLimit(1)).statusCode).toBe(400);
    expect((await setLimit(7)).statusCode).toBe(400);
    expect((await setLimit(2.5)).statusCode).toBe(400);
    expect((await setLimit(3, tokens.lea)).statusCode).toBe(403);
    expect((await send("GET", "/api/admin/family", tokens.damien)).json().maxProfiles).toBe(6);
  });

  it("au-delà, le serveur refuse : inviter comme créer un invité", async () => {
    await setLimit(3);
    const id = (await invite(IDS.lea)).json().id as string;
    expect((await accept(id, tokens.lea)).statusCode).toBe(200);
    expect((await addGuest("Zoé")).statusCode).toBe(200);
    // Damien, Léa, Zoé : trois profils, la famille est complète.
    expect(code(await invite(IDS.hugo))).toBe("family.full");
    expect(code(await addGuest("Noé"))).toBe("family.full");
  });

  it("une invitation en attente garde sa place ; baissée ensuite, son acceptation est refusée", async () => {
    const lea = (await invite(IDS.lea)).json().id as string;
    const hugo = (await invite(IDS.hugo)).json().id as string;
    await accept(lea, tokens.lea);
    await setLimit(2);
    expect(code(await accept(hugo, tokens.hugo))).toBe("family.full");
  });

  it("la baisser ne retire personne", async () => {
    const id = (await invite(IDS.lea)).json().id as string;
    await accept(id, tokens.lea);
    await addGuest("Zoé");
    await setLimit(2);
    const family = (await overview()).family;
    expect(family.profiles).toHaveLength(3);
    expect((await overview()).limits.maxProfiles).toBe(2);
  });
});
