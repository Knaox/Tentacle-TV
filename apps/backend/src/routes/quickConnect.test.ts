/**
 * La connexion rapide de bout en bout, sur les vraies routes, le vrai magasin
 * et le vrai pli scellé ; Jellyfin, la base et le relais sont simulés.
 */

import Fastify from "fastify";
import { afterEach, describe, expect, it, vi } from "vitest";

const state = vi.hoisted(() => ({
  features: { enabled: true, account: true, relay: true },
  addresses: ["https://tv.exemple.test"] as string[],
  relay: null as null | Record<string, unknown>,
  answers: [] as unknown[],
  recorded: [] as unknown[],
  paired: [] as unknown[],
  discarded: 0,
  refusal: null as null | { error: string },
}));

vi.mock("../middleware/auth", () => ({
  getTokenFromRequest: (request: { headers: Record<string, string> }) => request.headers["x-token"] ?? "jeton-personnel",
  requireAuth: async (request: { headers: Record<string, string>; user?: unknown }) => {
    request.user = { userId: "a1b2c3d4e5f60718293a4b5c6d7e8f90", username: "Léa", isAdmin: request.headers["x-admin"] === "1", session: request.headers["x-session"] ?? "personal" };
  },
  forgetValidatedTokenByHash: () => undefined,
}));
vi.mock("../serverCapabilities/declaredCapabilities", () => ({ capabilityGate: () => async () => undefined, isCapabilityDeclared: () => true }));
vi.mock("../quickConnect/quickConnectSettings", () => ({
  quickConnectFeatures: () => state.features,
  quickConnectSettings: () => state.features,
  saveQuickConnectSettings: async () => state.features,
  serverIdentity: async () => ({ serverId: "serveur-1", serverName: "Maison" }),
  knownServerAddresses: (options: { reachedAt?: string | null }) => [...state.addresses, ...(options.reachedAt ? [options.reachedAt] : [])],
  noteJellyfinQuickConnect: () => undefined,
}));
vi.mock("../quickConnect/accountSession", () => ({
  prepareAccountSession: async (input: { approverToken: string; deviceName: string }) => ({
    ok: true,
    prepared: {
      jellyfinDeviceId: "appareil-jellyfin",
      redeem: async () => ({ session: "account", AccessToken: `jeton-neuf-pour-${input.deviceName}`, User: { Id: "u1", Name: "Léa" }, ServerId: "jf", DeviceId: "appareil-jellyfin" }),
      discard: async () => void (state.discarded += 1),
    },
  }),
}));
vi.mock("../quickConnect/relayClient", () => ({
  resolveRelayCode: async () => (state.relay ? { ok: true, request: state.relay } : { ok: false, reason: "unknown" }),
  answerRelayCode: async (input: unknown) => (state.answers.push(input), true),
}));
vi.mock("../quickConnect/sessionRegistry", () => ({
  recordQuickConnectSession: async (session: unknown) => void state.recorded.push(session),
  listQuickConnectSessions: async (userId: string | null) => [{ id: "s1", scope: userId ?? "toutes" }],
  revokeQuickConnectSession: async (id: string) => (id === "s1" ? "revoked" : "missing"),
}));
vi.mock("../services/db", () => ({ getPrisma: () => ({ pairedDevice: { create: async (row: unknown) => void state.paired.push(row) } }), hasPrisma: () => true }));
vi.mock("../services/jwt", () => ({ signDeviceToken: async () => "jeton-appareil", hashToken: (token: string) => `empreinte:${token}` }));
vi.mock("../services/deviceJellyfinToken", () => ({ provisionOwnJellyfinToken: () => undefined }));
vi.mock("../services/accountAccess/connectRefusal", () => ({ connectRefusal: async () => state.refusal }));
vi.mock("../services/family/familyConfig", () => ({ isReviewAccount: async () => false }));
vi.mock("../setup/jellyfin/hostLanAddress", () => ({ hostLanAddress: () => null }));

import { quickConnectRoutes } from "./quickConnect";
import { quickConnectRequests, verifierOf } from "../quickConnect/requestStore";
import { generateDeviceKeyPair, openSealed } from "../quickConnect/sealing";
import { quickConnectRelayCheckChar } from "../quickConnect/quickConnectContract";

async function app() {
  const server = Fastify();
  await server.register(quickConnectRoutes, { prefix: "/api/quick-connect" });
  return server;
}
type App = Awaited<ReturnType<typeof app>>;
const post = (server: App, path: string, payload: unknown, headers: Record<string, string> = {}) =>
  server.inject({ method: "POST", url: `/api/quick-connect${path}`, payload: payload as object, headers });

const initiate = (server: App, secret: string, extra: Record<string, unknown> = {}) =>
  post(server, "/initiate", { kind: "tv", deviceName: "TV du salon", verifier: verifierOf(secret), ...extra });
const SECRET = "s".repeat(43);

afterEach(() => {
  // Chaque essai repart d'un magasin vide.
  quickConnectRequests.clear();
  Object.assign(state, { features: { enabled: true, account: true, relay: true }, addresses: ["https://tv.exemple.test"], relay: null, answers: [], recorded: [], paired: [], discarded: 0, refusal: null });
});

describe("connexion rapide : une TV sur le réseau", () => {
  it("le code désigne, le secret retire — une seule fois", async () => {
    const server = await app();
    const started = (await initiate(server, SECRET)).json();
    expect(started).toMatchObject({ expiresIn: 300, interval: 2, serverId: "serveur-1", serverName: "Maison" });
    expect(started.code).toMatch(/^[0-9]{6}$/);
    expect((await post(server, "/claim", { secret: SECRET })).json()).toEqual({ status: "pending", interval: 2 });

    const found = (await post(server, "/lookup", { code: started.code })).json();
    expect(found).toMatchObject({ kind: "tv", deviceName: "TV du salon", grants: "device", origin: "local", via: "server", keyVerified: false });
    // Le code seul ne retire rien : il faut le secret de l'appareil.
    expect((await post(server, "/claim", { secret: "x".repeat(43) })).json()).toEqual({ status: "expired" });
    expect((await post(server, "/approve", { requestId: found.requestId })).json()).toEqual({ approved: true, deviceName: "TV du salon" });
    // L'appareil ne naît qu'au retrait.
    expect(state.paired).toHaveLength(0);

    const claimed = (await post(server, "/claim", { secret: SECRET })).json();
    expect(claimed.status).toBe("approved");
    expect(claimed.delivered).toMatchObject({ session: "device", token: "jeton-appareil", user: { name: "Léa" }, server: { serverId: "serveur-1" } });
    expect(state.paired).toHaveLength(1);
    expect((await post(server, "/claim", { secret: SECRET })).json()).toEqual({ status: "expired" });
  });

  it("refusée : l'appareil l'apprend", async () => {
    const server = await app();
    const { code } = (await initiate(server, SECRET)).json();
    const { requestId } = (await post(server, "/lookup", { code })).json();
    expect((await post(server, "/deny", { requestId })).statusCode).toBe(200);
    expect((await post(server, "/claim", { secret: SECRET })).json()).toEqual({ status: "denied" });
  });

  it("seule une session PERSONNELLE valide : ni TV, ni profil, ni « voir en tant que »", async () => {
    const server = await app();
    const { code } = (await initiate(server, SECRET)).json();
    for (const session of ["tvLegacy", "tvProfile", "impersonation"]) {
      for (const [path, body] of [["/lookup", { code }], ["/approve", { requestId: "0".repeat(32) }], ["/deny", { requestId: "0".repeat(32) }]] as const) {
        const res = await post(server, path, body, { "x-session": session });
        expect([res.statusCode, res.json()]).toEqual([403, { error: "personal_session_required" }]);
      }
    }
  });

  it("un compte que Jellyfin refuse ne valide pas ; la demande reste en attente", async () => {
    const server = await app();
    const { code } = (await initiate(server, SECRET)).json();
    const { requestId } = (await post(server, "/lookup", { code })).json();
    state.refusal = { error: "account_access" };
    expect((await post(server, "/approve", { requestId })).statusCode).toBe(403);
    expect((await post(server, "/claim", { secret: SECRET })).json().status).toBe("pending");
  });

  it("codes inconnus ou mal formés : 404, et cinq demandes au plus par adresse", async () => {
    const server = await app();
    expect((await post(server, "/lookup", { code: "000000" })).statusCode).toBe(404);
    expect((await post(server, "/lookup", { code: "12" })).statusCode).toBe(404);
    for (let index = 0; index < 5; index += 1) expect((await initiate(server, `${index}`.repeat(43))).statusCode).toBe(200);
    expect((await initiate(server, "z".repeat(43))).json()).toEqual({ error: "too_many_requests" });
  });
});

describe("connexion rapide : une session de compte", () => {
  it("un téléphone reçoit la forme d'une connexion, inscrite au registre", async () => {
    const server = await app();
    const { code } = (await initiate(server, SECRET, { kind: "mobile", deviceName: "iPhone de Léa" })).json();
    const found = (await post(server, "/lookup", { code }, { "x-admin": "1" })).json();
    expect(found).toMatchObject({ grants: "account", administrator: true });
    await post(server, "/approve", { requestId: found.requestId });
    const claimed = (await post(server, "/claim", { secret: SECRET })).json();
    expect(claimed.delivered).toMatchObject({ session: "account", AccessToken: "jeton-neuf-pour-iPhone de Léa", DeviceId: "appareil-jellyfin" });
    expect(state.recorded).toEqual([expect.objectContaining({ kind: "mobile", origin: "local", jellyfinDeviceId: "appareil-jellyfin" })]);
  });

  it("coupée (réglage, ou Quick Connect de Jellyfin) : refusée dès la demande ; une TV passe encore", async () => {
    const server = await app();
    state.features = { enabled: true, account: false, relay: true };
    expect((await initiate(server, SECRET, { kind: "desktop" })).json()).toEqual({ error: "account_sessions_unavailable" });
    expect((await initiate(server, SECRET)).statusCode).toBe(200);
    state.features = { enabled: false, account: false, relay: false };
    expect((await initiate(server, "t".repeat(43))).json()).toEqual({ error: "disabled" });
  });

  it("avec une clé : la session part scellée, jamais en clair, et dit les adresses du serveur", async () => {
    const server = await app();
    const device = generateDeviceKeyPair();
    const { code } = (await initiate(server, SECRET, { kind: "desktop", deviceName: "Mac", key: device.publicKey })).json();
    // La clé lue sur l'écran n'est pas celle de la demande : altérée en chemin.
    expect((await post(server, "/lookup", { code, key: generateDeviceKeyPair().publicKey })).json()).toEqual({ error: "key_mismatch" });
    const found = (await post(server, "/lookup", { code, key: device.publicKey })).json();
    expect(found.keyVerified).toBe(true);
    await post(server, "/approve", { requestId: found.requestId });
    const res = await post(server, "/claim", { secret: SECRET });
    expect(res.body).not.toContain("jeton-neuf");
    const opened = JSON.parse(openSealed(device.privateKey, res.json().sealed)!.toString("utf8"));
    expect(opened).toMatchObject({ session: "account", AccessToken: "jeton-neuf-pour-Mac" });
    expect(opened.server).toEqual({ serverId: "serveur-1", reachedAt: "http://localhost", addresses: ["https://tv.exemple.test", "http://localhost"] });
  });

  it("une clé que X25519 refuse est écartée à la demande", async () => {
    const res = await initiate(await app(), SECRET, { key: Buffer.alloc(32).toString("base64url") });
    expect([res.statusCode, res.json()]).toEqual([400, { error: "invalid_request" }]);
  });
});

describe("connexion rapide : par le relais", () => {
  const body = "K7QF2M9";
  const code = body + quickConnectRelayCheckChar(body);

  it("le serveur résout le code, donne SES ADRESSES au relais — rien d'autre — et remet la session chez lui", async () => {
    const server = await app();
    state.relay = { verifier: verifierOf(SECRET), kind: "tv", deviceName: "TV des grands-parents", sameNetwork: false, answerKey: "k".repeat(32) };
    const found = (await post(server, "/lookup", { code: `${code.slice(0, 4)}-${code.slice(4)}` })).json();
    expect(found).toMatchObject({ via: "relay", origin: "remote", deviceName: "TV des grands-parents" });
    expect((await post(server, "/approve", { requestId: found.requestId })).statusCode).toBe(200);
    expect(state.answers).toEqual([{ code, answerKey: "k".repeat(32), serverId: "serveur-1", addresses: ["https://tv.exemple.test"] }]);
    expect(JSON.stringify(state.answers)).not.toContain("jeton");
    expect((await post(server, "/claim", { secret: SECRET })).json().delivered.session).toBe("device");
  });

  it("une faute de frappe est refusée SANS interroger le relais ; sans adresse, rien n'est préparé", async () => {
    const server = await app();
    state.relay = { verifier: verifierOf(SECRET), kind: "mobile", deviceName: "Téléphone", sameNetwork: false, answerKey: "k".repeat(32) };
    const typo = (code[0] === "A" ? "B" : "A") + code.slice(1);
    expect((await post(server, "/lookup", { code: typo })).statusCode).toBe(404);
    expect(quickConnectRequests.size()).toBe(0);
    state.addresses = [];
    const found = (await post(server, "/lookup", { code })).json();
    expect((await post(server, "/approve", { requestId: found.requestId })).json()).toEqual({ error: "no_address" });
    expect(state.answers).toHaveLength(0);
  });
});

describe("connexion rapide : les sessions ouvertes par code", () => {
  it("les siennes ; toutes pour un administrateur ; révocation", async () => {
    const server = await app();
    const list = (headers: Record<string, string>, query = "") => server.inject({ method: "GET", url: `/api/quick-connect/sessions${query}`, headers });
    expect((await list({})).json()[0].scope).toBe("a1b2c3d4e5f60718293a4b5c6d7e8f90");
    expect((await list({}, "?all=1")).json()[0].scope).toBe("a1b2c3d4e5f60718293a4b5c6d7e8f90");
    expect((await list({ "x-admin": "1" }, "?all=1")).json()[0].scope).toBe("toutes");
    expect((await server.inject({ method: "DELETE", url: "/api/quick-connect/sessions/s1" })).statusCode).toBe(200);
    expect((await server.inject({ method: "DELETE", url: "/api/quick-connect/sessions/autre" })).statusCode).toBe(404);
    expect((await list({ "x-session": "tvLegacy" })).statusCode).toBe(403);
  });
});
