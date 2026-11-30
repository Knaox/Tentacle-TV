/**
 * La seconde barrière des vues d'extension : une requête marquée
 * `X-Tentacle-View` ne passe que sous `/api/plugins/<id>/` de SON extension.
 */

import Fastify from "fastify";
import { describe, expect, it, vi } from "vitest";

vi.mock("../services/pluginManager", () => ({
  isValidPluginId: (id: string) => /^[a-z0-9][a-z0-9._-]{0,63}$/.test(id),
}));

import { pluginViewGuard } from "./viewGuard";

async function server() {
  const app = Fastify();
  app.addHook("onRequest", pluginViewGuard);
  app.all("/*", async () => ({ reached: true }));
  await app.ready();
  return app;
}

describe("la borne des vues, côté serveur", () => {
  it("laisse passer une requête de vue sous la racine de son extension", async () => {
    const app = await server();
    const reply = await app.inject({ url: "/api/plugins/sillon/views/requests?lang=fr", headers: { "x-tentacle-view": "sillon" } });
    expect(reply.statusCode).toBe(200);
  });

  it("ne regarde pas une requête sans l'en-tête", async () => {
    const app = await server();
    expect((await app.inject({ url: "/api/admin/users" })).statusCode).toBe(200);
  });

  it.each([
    ["/api/admin/users", "sillon"],
    ["/api/plugins/seer/requests", "sillon"],
    ["/api/plugins/sillon/a/%2e%2e/%2e%2e/admin", "sillon"],
    ["/api/plugins/sillon/a%2Fb", "sillon"],
    ["/api/plugins/sillon", "sillon"],
    ["/api/plugins/sillon/x", "../admin"],
    ["/api/plugins/sillon/x", ""],
  ])("refuse %s marquée pour « %s »", async (url, plugin) => {
    const app = await server();
    const reply = await app.inject({ url, headers: { "x-tentacle-view": plugin } });
    expect(reply.statusCode).toBe(403);
    expect(reply.json()).toEqual({ error: "view_out_of_bounds" });
  });
});
