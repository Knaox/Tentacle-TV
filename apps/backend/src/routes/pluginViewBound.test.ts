/**
 * Une VUE d'extension n'atteint jamais une route du CŒUR, même sous
 * `/api/plugins/<son id>/` : sa configuration, son proxy d'administration, ses
 * outils, sa mise à jour, son retrait. Sans cette garde, un bouton d'une vue
 * (`call` PUT `/tools/yt-dlp`, corps `{ allowed: true }`) faisait ouvrir un
 * outil du serveur par le jeton de l'administrateur qui le touchait.
 *
 * Monté sur les VRAIES routes (`pluginRoutes`) : une route du cœur ajoutée
 * dans cette portée est couverte d'office.
 */

import Fastify from "fastify";
import { rmSync } from "fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../services/dataDir", async () => {
  const { tmpdir } = await import("os");
  const path = await import("path");
  return { DATA_ROOT: path.join(tmpdir(), `tentacle-view-bound-${process.pid}`) };
});
// L'administrateur en session personnelle : la garde des vues passe AVANT lui.
vi.mock("../middleware/auth", () => ({
  requireAuth: async () => {},
  requireAdmin: async () => {},
  requirePersonalAdmin: async () => {},
}));

import { DATA_DIR, saveInstalled } from "../services/pluginManager";
import { pluginViewGuard } from "../plugins/viewGuard";
import { pluginRoutes } from "./plugins";

const VIEW = { "x-tentacle-view": "sillon" };
const JSON_BODY = { "content-type": "application/json" };

/** Le serveur tel qu'il se monte : la borne générale, les routes du cœur, puis celles de l'extension. */
async function server() {
  const app = Fastify();
  app.addHook("onRequest", pluginViewGuard);
  await app.register(pluginRoutes, { prefix: "/api/plugins" });
  // Les routes que l'extension sert elle-même vivent dans une AUTRE portée (relais, extension en processus).
  await app.register(async (scope) => {
    scope.all("/api/plugins/:pluginId/*", async () => ({ served: "extension" }));
  });
  await app.ready();
  return app;
}

/** Les routes du cœur qui portent l'identifiant de l'extension — celles qu'un chemin de vue sait écrire. */
const CORE_ROUTES: Array<[method: "GET" | "POST" | "PUT" | "DELETE", url: string, body?: unknown]> = [
  ["PUT", "/api/plugins/sillon/tools/yt-dlp", { allowed: true }],
  ["POST", "/api/plugins/sillon/proxy", { url: "http://127.0.0.1:9/" }],
  ["GET", "/api/plugins/sillon/config"],
  ["PUT", "/api/plugins/sillon/config", { enabled: true }],
  ["PUT", "/api/plugins/sillon/toggle"],
  ["POST", "/api/plugins/sillon/update"],
  ["GET", "/api/plugins/sillon/runtime"],
  ["GET", "/api/plugins/sillon/status"],
  ["GET", "/api/plugins/sillon/setup"],
  ["POST", "/api/plugins/sillon/setup", {}],
  ["POST", "/api/plugins/sillon/setup/test", {}],
  ["GET", "/api/plugins/sillon/bundle"],
];

beforeEach(() => {
  rmSync(DATA_DIR, { recursive: true, force: true });
  saveInstalled([{
    id: "22222222-2222-4222-8222-222222222222", pluginId: "sillon", sourceId: "local", name: "Sillon",
    version: "0.1.0", enabled: true, config: { enabled: true }, installedAt: "2026-11-14T00:00:00.000Z",
  }]);
});
afterEach(() => rmSync(DATA_DIR, { recursive: true, force: true }));

describe("une vue d'extension et les routes du cœur", () => {
  it.each(CORE_ROUTES)("refuse %s %s à une requête de vue", async (method, url, body) => {
    const app = await server();
    const reply = await app.inject({
      method, url, headers: body === undefined ? VIEW : { ...VIEW, ...JSON_BODY }, payload: body === undefined ? undefined : JSON.stringify(body),
    });
    await app.close();
    expect(reply.statusCode).toBe(403);
    expect(reply.json()).toEqual({ error: "view_out_of_bounds" });
  });

  it("ne change rien pour l'administration, qui ne porte pas l'en-tête", async () => {
    const app = await server();
    const config = await app.inject({ method: "GET", url: "/api/plugins/sillon/config" });
    const status = await app.inject({ method: "GET", url: "/api/plugins/sillon/status" });
    await app.close();
    expect(config.statusCode).toBe(200);
    expect(config.json()).toEqual({ enabled: true });
    expect(status.statusCode).toBe(200);
  });

  it("laisse une vue appeler les routes que SON extension sert", async () => {
    const app = await server();
    const read = await app.inject({ method: "GET", url: "/api/plugins/sillon/views/requests?lang=fr", headers: VIEW });
    const write = await app.inject({ method: "POST", url: "/api/plugins/sillon/views/admin/settings", headers: VIEW });
    await app.close();
    expect(read.json()).toEqual({ served: "extension" });
    expect(write.json()).toEqual({ served: "extension" });
  });

  it("la configuration n'a pas bougé : aucune écriture d'une vue n'a atteint le cœur", async () => {
    const app = await server();
    await app.inject({
      method: "PUT", url: "/api/plugins/sillon/config", headers: { ...VIEW, ...JSON_BODY }, payload: JSON.stringify({ enabled: false, pirate: true }),
    });
    const config = await app.inject({ method: "GET", url: "/api/plugins/sillon/config" });
    await app.close();
    expect(config.json()).toEqual({ enabled: true });
  });
});
