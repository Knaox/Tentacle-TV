/**
 * L'invitation de la connexion rapide derrière la VRAIE porte (`requireAuth`) : un profil de la Famille — un
 * invité compris — et une TV jumelée regardent, ils n'ouvrent pas le compte à un autre appareil. Rien n'est créé,
 * et aucune demande d'un téléphone ne leur est montrée.
 */

import Fastify, { type FastifyInstance } from "fastify";
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { createFakeJellyfin, fakeJellyfinFetch } from "./fakeJellyfinDevices";
import { createPairingDb } from "./fakePairingDb";

const h = vi.hoisted(() => {
  // La capacité n'est déclarée qu'à partir de cette version (`declaredCapabilities.ts`).
  process.env.TENTACLE_SERVER_VERSION = "1.61.0";
  return { db: null as ReturnType<typeof import("./fakePairingDb").createPairingDb> | null };
});

vi.mock("../src/services/configStore", () => ({
  getJellyfinUrl: () => "http://jf.test",
  getJellyfinApiKey: () => "cle-admin",
  getPublicUrl: () => null,
  getConfigValue: () => null,
  setConfigValue: async () => undefined,
}));
vi.mock("../src/services/jwt", () => ({
  hashToken: (value: string) => `h:${value}`,
  signDeviceToken: async () => "jeton",
  verifyImpersonationToken: async () => null,
  verifyDeviceToken: async (token: string) => {
    if (token.startsWith("jwt-profil-")) {
      // Le jeton se dit administrateur : la porte ne doit pas le croire.
      return { userId: "u-lea", username: "Léa", isAdmin: true, deviceId: "d", type: "paired_device", scope: "profile", pairingId: "pd-1" };
    }
    return token.startsWith("jwt-") ? { userId: "u1", username: "Damien", isAdmin: true, deviceId: "d", type: "paired_device" } : null;
  },
  verifyTvPairingToken: async () => null,
}));
vi.mock("../src/services/db", () => ({ hasPrisma: () => true, getPrisma: () => h.db!.client }));
vi.mock("../src/services/deviceSessions/deviceAuth", () => ({ pairedDeviceIdForHash: async (hash: string) => `derive-${hash}` }));
vi.mock("../src/services/deviceSessions/gateway", () => ({ endPairedDeviceSessions: async () => undefined }));
vi.mock("../src/services/wsManager", () => ({ revokeDeviceByTokenHash: () => undefined, endProfileSessionSockets: () => undefined }));

import { quickConnectInviteRoutes } from "../src/routes/quickConnectInvite";
import { quickConnectInvites } from "../src/quickConnect/inviteStore";
import { resetPairedDeviceStatusForTests } from "../src/services/pairedDeviceStatus";

const PROFILE = "jwt-profil-lea.a.b";
const TV = "jwt-chambre.a.b";
let app: FastifyInstance;

beforeAll(async () => {
  vi.stubGlobal("fetch", vi.fn(fakeJellyfinFetch(createFakeJellyfin())));
  app = Fastify();
  await app.register(quickConnectInviteRoutes, { prefix: "/api/quick-connect" });
});
afterAll(async () => {
  await app.close();
  vi.unstubAllGlobals();
});
beforeEach(async () => {
  h.db = createPairingDb();
  resetPairedDeviceStatusForTests();
  // La TV du salon passée aux profils, la session de Léa dessus, et une TV d'avant.
  const create = (data: Record<string, unknown>) => h.db!.client.pairedDevice.create({ data } as never);
  await create({ tokenHash: "h:tvp-salon.a.b", jellyfinUserId: "u1", name: "Apple TV", profilesSince: new Date() });
  await create({ tokenHash: `h:${PROFILE}`, jellyfinUserId: "u-lea", name: "Apple TV", parentId: "pd-1", profileKind: "guest" });
  await create({ tokenHash: `h:${TV}`, jellyfinUserId: "u1", name: "Apple TV 2" });
});

describe("inviter un téléphone, derrière la vraie porte", () => {
  it.each([["un profil de la Famille", PROFILE], ["une TV jumelée", TV]])("%s : refusé, rien n'est créé", async (_who, token) => {
    for (const [path, payload] of [["/invite", {}], ["/invite/status", { inviteId: "0".repeat(32) }], ["/invite/cancel", { inviteId: "0".repeat(32) }]] as const) {
      const res = await app.inject({ method: "POST", url: `/api/quick-connect${path}`, payload, headers: { authorization: `Bearer ${token}` } });
      expect([res.statusCode, res.json()], path).toEqual([403, { error: "personal_session_required" }]);
    }
    expect(quickConnectInvites.size()).toBe(0);
  });

  it("personne : 401", async () => {
    expect((await app.inject({ method: "POST", url: "/api/quick-connect/invite", payload: {} })).statusCode).toBe(401);
  });
});
