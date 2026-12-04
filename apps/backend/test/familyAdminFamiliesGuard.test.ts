/**
 * Les familles composées par l'administration — QUI les appelle (1.50.0, `family.adminFamilies`) :
 * un administrateur en session PERSONNELLE, et lui seul. Chaque autre appelant est refusé sur
 * CHACUNE des huit routes, sans rien écrire : pas de jeton, un compte qui n'administre pas, une
 * TV (jeton d'avant, jeton de jumelage, session de profil — celle de l'administrateur comprise,
 * gestion ouverte ou non), une session de profil du bureau, « voir en tant que ».
 */

import type { FastifyInstance } from "fastify";
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => {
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
import { IDS, enroll, openProfile, pairTv, resetCaches, seedUsers } from "./familyHarness";
import { buildPickerApp, pickSession, sender } from "./familyPickerHarness";
import { signImpersonationToken } from "../src/services/jwt";
import { FAMILY_ROUTES, familyPath, type FamilyRouteName } from "../src/family/familyRoutes";

let app: FastifyInstance;
let tokens: ReturnType<typeof seedUsers>;
let send: ReturnType<typeof sender>;
let familyId: string;

const ADMIN_ROUTES = [
  "adminFamilies",
  "adminFamilyCandidates",
  "adminCreateFamily",
  "adminDissolveFamily",
  "adminSetFamilyOwner",
  "adminAddFamilyMember",
  "adminSetFamilyMember",
  "adminRemoveFamilyMember",
] as const satisfies readonly FamilyRouteName[];

beforeAll(async () => {
  vi.stubGlobal("fetch", (input: string | URL, init?: RequestInit) => h.fetch!(input, init));
  app = await buildPickerApp();
  send = sender(app);
});
afterAll(async () => {
  await app.close();
  vi.unstubAllGlobals();
  delete process.env.TENTACLE_SERVER_VERSION;
});
beforeEach(async () => {
  h.state = freshState();
  h.fetch = fakeJellyfinUsersFetch(h.state.jf);
  resetCaches();
  tokens = seedUsers(h.state);
  // La famille de Damien (administrateur), Léa membre : composée par l'administration.
  familyId = (await send("POST", "/api/admin/family/families", tokens.damien, { ownerUserId: IDS.damien, members: [{ userId: IDS.lea }] })).json().id;
});

/** Chaque route, avec un corps VALIDE : seul l'appelant la fait refuser. */
function calls(): Array<{ name: FamilyRouteName; method: "GET" | "POST" | "PUT" | "DELETE"; url: string; body?: unknown }> {
  const params = { familyId, userId: IDS.lea };
  const bodies: Partial<Record<FamilyRouteName, unknown>> = {
    adminCreateFamily: { ownerUserId: IDS.cache, members: [] },
    adminAddFamilyMember: { userId: IDS.hugo },
    adminSetFamilyMember: { role: "parent" },
    adminSetFamilyOwner: { userId: IDS.lea },
  };
  return ADMIN_ROUTES.map((name) => ({ name, method: FAMILY_ROUTES[name].method, url: familyPath(name, params), body: bodies[name] }));
}

const snapshot = () => JSON.stringify([h.state!.db.data.family, h.state!.db.data.familyMember]);

async function refusedEverywhere(token: string | null, status: number, code?: string): Promise<void> {
  const before = snapshot();
  for (const call of calls()) {
    const res = token === null
      ? await app.inject({ method: call.method, url: call.url, ...(call.body !== undefined && { payload: call.body as object }) })
      : await send(call.method, call.url, token, call.body);
    expect([call.name, res.statusCode]).toEqual([call.name, status]);
    if (code) expect([call.name, res.json().code]).toEqual([call.name, code]);
  }
  expect(snapshot()).toBe(before);
}

describe("les huit routes n'admettent qu'un administrateur en session personnelle", () => {
  it("le contrat : appelant `admin` seul, sous /api/admin, aucun secret dans l'URL", () => {
    for (const name of ADMIN_ROUTES) {
      expect(FAMILY_ROUTES[name].callers).toEqual(["admin"]);
      expect(FAMILY_ROUTES[name].path.startsWith("/api/admin/family/families")).toBe(true);
    }
  });

  it("l'administrateur en session personnelle passe partout", async () => {
    // Le transfert en dernier : il fait de Léa la propriétaire, qu'aucun réglage de membre ne vise plus.
    const passing = calls().filter((entry) => !["adminDissolveFamily", "adminRemoveFamilyMember", "adminSetFamilyOwner"].includes(entry.name));
    for (const call of [...passing, ...calls().filter((entry) => entry.name === "adminSetFamilyOwner")]) {
      expect([call.name, (await send(call.method, call.url, tokens.damien, call.body)).statusCode]).toEqual([call.name, 200]);
    }
  });

  it("sans jeton : 401", async () => {
    await refusedEverywhere(null, 401);
  });

  it("un compte qui n'administre pas, même propriétaire ou membre d'une famille : 403", async () => {
    await refusedEverywhere(tokens.lea, 403);
    await refusedEverywhere(tokens.hugo, 403);
  });

  it("une TV d'avant les profils, et son jeton de jumelage « profils seuls »", async () => {
    const legacy = await pairTv(h.state!, IDS.damien, "Damien");
    await refusedEverywhere(legacy, 403, "family.personal_session_required");
    const other = await pairTv(h.state!, IDS.damien, "Damien", "Salon");
    await refusedEverywhere(await enroll(app, other), 401);
  });

  it("la session de profil de l'ADMINISTRATEUR sur sa TV, gestion ouverte par son code comprise", async () => {
    await send("PUT", "/api/family/pin", tokens.damien, { pin: "4821" });
    const pairing = await enroll(app, await pairTv(h.state!, IDS.damien, "Damien"));
    const opened = await openProfile(app, pairing, { profileId: IDS.damien, pin: "4821" });
    expect(opened.statusCode).toBe(200);
    const profile = opened.json().token as string;
    // La gestion de la famille lui est ouverte (son code)…
    expect((await send("GET", "/api/family", profile)).statusCode).toBe(200);
    // … jamais les familles du serveur : une session de profil n'administre rien.
    await refusedEverywhere(profile, 403, "family.personal_session_required");
  });

  it("une session de profil du bureau, ouverte depuis la session personnelle de l'administrateur", async () => {
    const profile = await pickSession(app, tokens.damien, IDS.lea);
    await refusedEverywhere(profile, 403, "family.personal_session_required");
  });

  it("« voir en tant que » : ni au nom d'un compte, ni au nom de l'administrateur lui-même", async () => {
    const asLea = await signImpersonationToken({ userId: IDS.lea, username: "Léa", adminUserId: IDS.damien, adminUsername: "Damien" });
    await refusedEverywhere(asLea, 403, "family.personal_session_required");
    const asSelf = await signImpersonationToken({ userId: IDS.damien, username: "Damien", adminUserId: IDS.damien, adminUsername: "Damien" });
    await refusedEverywhere(asSelf, 403, "family.personal_session_required");
  });
});
