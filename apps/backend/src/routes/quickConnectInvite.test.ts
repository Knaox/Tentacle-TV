/**
 * La connexion rapide dans l'autre sens, de bout en bout, sur les vraies routes, les vrais magasins et le vrai
 * pli scellé ; Jellyfin et la base sont simulés. L'appareil connecté invite, le téléphone lit le code.
 */

import Fastify from "fastify";
import { afterEach, describe, expect, it, vi } from "vitest";

const LEA = "a1b2c3d4e5f60718293a4b5c6d7e8f90";
const state = vi.hoisted(() => ({
  features: { enabled: true, account: true, relay: true },
  absent: new Set<string>(),
  recorded: [] as unknown[],
  review: false,
}));

vi.mock("../middleware/auth", () => ({
  getTokenFromRequest: () => "jeton-personnel",
  requireAuth: async (request: { headers: Record<string, string>; user?: unknown }, reply: { status: (code: number) => { send: (body: unknown) => unknown } }) => {
    if (request.headers["x-session"] === "none") return reply.status(401).send({ message: "Unauthorized" });
    request.user = { userId: request.headers["x-user"] ?? "a1b2c3d4e5f60718293a4b5c6d7e8f90", username: "Léa", isAdmin: request.headers["x-admin"] === "1", session: request.headers["x-session"] ?? "personal" };
  },
  forgetValidatedTokenByHash: () => undefined,
}));
vi.mock("../serverCapabilities/declaredCapabilities", () => ({
  capabilityGate: (key: string) => async (_request: unknown, reply: { status: (code: number) => { send: (body: unknown) => unknown } }) => {
    if (state.absent.has(key)) return reply.status(404).send({ error: "not_available" });
  },
  isCapabilityDeclared: () => true,
}));
vi.mock("../quickConnect/quickConnectSettings", () => ({
  quickConnectFeatures: () => state.features,
  quickConnectSettings: () => state.features,
  serverIdentity: async () => ({ serverId: "serveur-1", serverName: "Maison" }),
  knownServerAddresses: (options: { home: boolean; reachedAt?: string | null }) => ["https://tv.exemple.test", ...(options.home && options.reachedAt ? [options.reachedAt] : [])],
  noteJellyfinQuickConnect: () => undefined,
}));
vi.mock("../quickConnect/accountSession", () => ({
  prepareAccountSession: async (input: { deviceName: string }) => ({
    ok: true,
    prepared: {
      jellyfinDeviceId: "appareil-jellyfin",
      redeem: async () => ({ session: "account", AccessToken: `jeton-neuf-pour-${input.deviceName}`, User: { Id: "u1", Name: "Léa" }, DeviceId: "appareil-jellyfin" }),
      discard: async () => undefined,
    },
  }),
}));
vi.mock("../quickConnect/sessionRegistry", () => ({ recordQuickConnectSession: async (session: unknown) => void state.recorded.push(session) }));
vi.mock("../services/db", () => ({ getPrisma: () => ({}), hasPrisma: () => true }));
vi.mock("../services/jwt", () => ({ signDeviceToken: async () => "jeton-appareil", hashToken: (token: string) => `empreinte:${token}` }));
vi.mock("../services/deviceJellyfinToken", () => ({ provisionOwnJellyfinToken: () => undefined }));
vi.mock("../services/accountAccess/connectRefusal", () => ({ connectRefusal: async () => null }));
vi.mock("../services/family/familyConfig", () => ({ isReviewAccount: async () => state.review }));
vi.mock("../setup/jellyfin/hostLanAddress", () => ({ hostLanAddress: () => "192.168.1.20" }));

import { quickConnectRoutes } from "./quickConnect";
import { joinProof } from "../quickConnect/inviteProof";
import { quickConnectInvites } from "../quickConnect/inviteStore";
import { quickConnectRequests, verifierOf } from "../quickConnect/requestStore";
import { generateDeviceKeyPair, openSealed } from "../quickConnect/sealing";

async function app() {
  const server = Fastify();
  await server.register(quickConnectRoutes, { prefix: "/api/quick-connect" });
  return server;
}
type App = Awaited<ReturnType<typeof app>>;
const post = (server: App, path: string, payload: unknown = {}, headers: Record<string, string> = {}) =>
  server.inject({ method: "POST", url: `/api/quick-connect${path}`, payload: payload as object, headers });
const status = async (server: App, inviteId: string, headers: Record<string, string> = {}) => (await post(server, "/invite/status", { inviteId }, headers)).json();
const SECRET = "s".repeat(43);
/** Un compte neuf par essai : le compteur de gestes par heure est tenu par compte. */
let account = 0;
const someone = () => ({ "x-user": `${LEA.slice(0, -3)}${String((account += 1)).padStart(3, "0")}` });

const phone = (secret = SECRET, deviceName = "iPhone de Léa") => ({ kind: "mobile", deviceName, verifier: verifierOf(secret) });

afterEach(() => {
  quickConnectRequests.clear();
  quickConnectInvites.clear();
  vi.useRealTimers();
  Object.assign(state, { features: { enabled: true, account: true, relay: true }, absent: new Set(), recorded: [], review: false });
});

describe("invitation : le téléphone scanne l'ordinateur", () => {
  it("le QR code lu, l'ordinateur confirme, le téléphone retire une session scellée pour LUI", async () => {
    const server = await app();
    const me = someone();
    const invite = (await post(server, "/invite", {}, me)).json();
    expect(invite).toMatchObject({ expiresIn: 180, interval: 2, serverId: "serveur-1", serverName: "Maison", addresses: ["https://tv.exemple.test", "http://192.168.1.20"] });
    expect(invite.code).toMatch(/^[0-9]{6}$/);
    expect(await status(server, invite.inviteId, me)).toEqual({ status: "waiting", interval: 2 });

    const keys = generateDeviceKeyPair();
    const asked = { ...phone(), key: keys.publicKey, code: invite.code };
    const joined = await post(server, "/join", { ...asked, proof: joinProof(invite.pass, asked) }, { "x-session": "none" });
    expect([joined.statusCode, joined.json()]).toEqual([200, { expiresIn: 120, interval: 2, serverId: "serveur-1", serverName: "Maison" }]);
    // Lire le code ne donne RIEN : tant que l'ordinateur n'a pas confirmé, la demande attend.
    expect((await post(server, "/claim", { secret: SECRET })).json()).toEqual({ status: "pending", interval: 2 });

    const told = await status(server, invite.inviteId, { ...me, "x-admin": "1" });
    expect(told).toMatchObject({ status: "asked", request: { kind: "mobile", deviceName: "iPhone de Léa", grants: "account", origin: "local", via: "server", keyVerified: true, administrator: true } });
    expect((await post(server, "/approve", { requestId: told.request.requestId }, me)).json()).toEqual({ approved: true, deviceName: "iPhone de Léa" });
    expect(await status(server, invite.inviteId, me)).toEqual({ status: "ended" });

    const claimed = await post(server, "/claim", { secret: SECRET });
    expect(claimed.body).not.toContain("jeton-neuf");
    const opened = JSON.parse(openSealed(keys.privateKey, claimed.json().sealed)!.toString("utf8"));
    expect(opened).toMatchObject({ session: "account", AccessToken: "jeton-neuf-pour-iPhone de Léa" });
    expect(state.recorded).toEqual([expect.objectContaining({ kind: "mobile", jellyfinUserId: me["x-user"] })]);
    // Rejoué : le secret ne retire qu'une fois, le code n'a servi qu'une fois.
    expect((await post(server, "/claim", { secret: SECRET })).json()).toEqual({ status: "expired" });
    expect((await post(server, "/join", { ...phone("t".repeat(43)), code: invite.code })).json()).toEqual({ error: "already_used" });
  });

  it("deux téléphones sur le même code, au même instant : un seul passe", async () => {
    const server = await app();
    const me = someone();
    const invite = (await post(server, "/invite", {}, me)).json();
    const both = await Promise.all([
      post(server, "/join", { ...phone(), code: invite.code }),
      post(server, "/join", { ...phone("t".repeat(43), "Autre téléphone"), code: invite.code }),
    ]);
    expect(both.map((res) => res.statusCode).sort()).toEqual([200, 409]);
    expect(both.find((res) => res.statusCode === 409)!.json()).toEqual({ error: "already_used" });
    expect(quickConnectRequests.size()).toBe(1);
    // Le code tapé, sans QR code : la clé n'est pas dite vérifiée.
    expect((await status(server, invite.inviteId, me)).request.keyVerified).toBe(false);
  });

  it("« Ce n'est pas moi » : le téléphone l'apprend, et le code ne resservira pas", async () => {
    const server = await app();
    const me = someone();
    const invite = (await post(server, "/invite", {}, me)).json();
    await post(server, "/join", { ...phone(), code: invite.code });
    const { request } = await status(server, invite.inviteId, me);
    expect((await post(server, "/deny", { requestId: request.requestId }, me)).statusCode).toBe(200);
    expect((await post(server, "/claim", { secret: SECRET })).json()).toEqual({ status: "denied" });
    expect(await status(server, invite.inviteId, me)).toEqual({ status: "ended" });
    expect((await post(server, "/join", { ...phone(), code: invite.code })).json()).toEqual({ error: "already_used" });
  });

  it("expiré : le code après trois minutes, la confirmation après deux", async () => {
    vi.useFakeTimers({ toFake: ["Date"], now: Date.parse("2026-12-26T10:00:00Z") });
    const server = await app();
    const me = someone();
    const late = (await post(server, "/invite", {}, me)).json();
    vi.setSystemTime(Date.now() + 180_000);
    expect(await status(server, late.inviteId, me)).toEqual({ status: "ended" });
    expect((await post(server, "/join", { ...phone(), code: late.code })).json()).toEqual({ error: "unknown_code" });

    const read = (await post(server, "/invite", {}, me)).json();
    vi.setSystemTime(Date.now() + 170_000);
    expect((await post(server, "/join", { ...phone(), code: read.code })).statusCode).toBe(200);
    // Lu à la dernière seconde : le temps de confirmer reste entier.
    vi.setSystemTime(Date.now() + 119_000);
    expect((await status(server, read.inviteId, me)).status).toBe("asked");
    vi.setSystemTime(Date.now() + 2_000);
    expect(await status(server, read.inviteId, me)).toEqual({ status: "ended" });
    expect((await post(server, "/claim", { secret: SECRET })).json()).toEqual({ status: "expired" });
  });

  it("l'écran quitté : le code ne vaut plus rien, le téléphone cesse d'attendre", async () => {
    const server = await app();
    const me = someone();
    const invite = (await post(server, "/invite", {}, me)).json();
    await post(server, "/join", { ...phone(), code: invite.code });
    // Un autre compte ne ferme pas l'invitation du premier.
    await post(server, "/invite/cancel", { inviteId: invite.inviteId }, someone());
    expect((await post(server, "/claim", { secret: SECRET })).json().status).toBe("pending");
    await post(server, "/invite/cancel", { inviteId: invite.inviteId }, me);
    expect((await post(server, "/claim", { secret: SECRET })).json()).toEqual({ status: "expired" });
    expect((await post(server, "/join", { ...phone(), code: invite.code })).json()).toEqual({ error: "unknown_code" });
  });
});

describe("invitation : à qui elle est", () => {
  it("un autre compte ne la relève pas, ne la confirme pas, ne la refuse pas, ne la trouve pas par son code", async () => {
    const server = await app();
    const me = someone();
    const other = someone();
    const invite = (await post(server, "/invite", {}, me)).json();
    await post(server, "/join", { ...phone(), code: invite.code });
    const { request } = await status(server, invite.inviteId, me);
    expect(await status(server, invite.inviteId, other)).toEqual({ status: "ended" });
    for (const gesture of ["/approve", "/deny"]) expect((await post(server, gesture, { requestId: request.requestId }, other)).statusCode, gesture).toBe(404);
    const inner = quickConnectRequests.findById(request.requestId)!.code;
    expect((await post(server, "/lookup", { code: inner }, me)).json()).toEqual({ error: "unknown_code" });
    expect((await post(server, "/claim", { secret: SECRET })).json().status).toBe("pending");
  });

  it("seule une session PERSONNELLE invite : ni TV, ni profil de Famille, ni « voir en tant que », ni personne", async () => {
    const server = await app();
    for (const session of ["tvLegacy", "tvProfile", "impersonation"]) {
      for (const [path, body] of [["/invite", {}], ["/invite/status", { inviteId: "0".repeat(32) }], ["/invite/cancel", { inviteId: "0".repeat(32) }]] as const) {
        const res = await post(server, path, body, { "x-session": session });
        expect([res.statusCode, res.json()], `${session} ${path}`).toEqual([403, { error: "personal_session_required" }]);
      }
    }
    expect((await post(server, "/invite", {}, { "x-session": "none" })).statusCode).toBe(401);
    expect(quickConnectInvites.size()).toBe(0);
  });

  it("le compte de démonstration n'invite pas ; coupée par l'administration, la fonction se tait", async () => {
    const server = await app();
    state.review = true;
    expect((await post(server, "/invite", {}, someone())).json()).toEqual({ error: "demo_account" });
    state.review = false;
    const invite = (await post(server, "/invite", {}, someone())).json();
    state.features = { enabled: true, account: false, relay: true };
    expect((await post(server, "/invite", {}, someone())).json()).toEqual({ error: "account_sessions_unavailable" });
    expect((await post(server, "/join", { ...phone(), code: invite.code })).json()).toEqual({ error: "account_sessions_unavailable" });
    state.features = { enabled: false, account: false, relay: false };
    expect((await post(server, "/invite", {}, someone())).json()).toEqual({ error: "disabled" });
  });

  it("un serveur qui ne déclare pas la capacité n'a aucune de ces routes ; l'autre sens reste", async () => {
    state.absent.add("account.quickConnectInvite");
    const server = await app();
    for (const path of ["/invite", "/invite/status", "/invite/cancel", "/join"]) {
      const res = await post(server, path, { ...phone(), code: "482913" });
      expect([res.statusCode, res.json()], path).toEqual([404, { error: "not_available" }]);
    }
    expect((await post(server, "/initiate", phone())).statusCode).toBe(200);
  });
});

describe("invitation : la preuve du QR code", () => {
  it("une clé glissée en chemin est refusée, et le code reste bon pour le vrai téléphone", async () => {
    const server = await app();
    const me = someone();
    const invite = (await post(server, "/invite", {}, me)).json();
    const mine = { ...phone(), key: generateDeviceKeyPair().publicKey, code: invite.code };
    const proof = joinProof(invite.pass, mine);
    const swapped = await post(server, "/join", { ...mine, key: generateDeviceKeyPair().publicKey, proof });
    expect([swapped.statusCode, swapped.json()]).toEqual([409, { error: "key_mismatch" }]);
    expect((await status(server, invite.inviteId, me)).status).toBe("waiting");
    expect((await post(server, "/join", { ...mine, proof })).statusCode).toBe(200);
  });

  it("codes inconnus ou mal formés, clé impossible", async () => {
    const server = await app();
    expect((await post(server, "/join", { ...phone(), code: "000000" })).statusCode).toBe(404);
    for (const body of [{ ...phone(), code: "12" }, { ...phone(), code: "K7QF2M9H" }, { code: "482913" }, { ...phone(), code: "482913", key: Buffer.alloc(32).toString("base64url") }]) {
      expect((await post(server, "/join", body)).json()).toEqual({ error: "invalid_request" });
    }
  });
});
