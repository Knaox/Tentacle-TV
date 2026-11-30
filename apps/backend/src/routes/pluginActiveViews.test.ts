/**
 * Le bloc `views` de `/api/plugins/active` (capacité `plugins.views`, 1.50.0) :
 * les pages qu'une extension sert en vues déclaratives, réduites à celles que
 * la navigation montre à CE compte (une page d'administration, à un
 * administrateur seulement). Un serveur d'avant la capacité n'en dit rien : la
 * réponse d'avant, octet pour octet.
 */

import Fastify from "fastify";
import { mkdirSync, rmSync, writeFileSync } from "fs";
import { join } from "path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { FastifyRequest } from "fastify";

const serverVersion = vi.hoisted(() => ({ value: "1.50.0" }));
const viewer = vi.hoisted(() => ({ isAdmin: true }));
vi.mock("../services/version", () => ({
  get BACKEND_VERSION() {
    return serverVersion.value;
  },
}));
vi.mock("../services/dataDir", async () => {
  const { tmpdir } = await import("os");
  const path = await import("path");
  return { DATA_ROOT: path.join(tmpdir(), `tentacle-active-views-${process.pid}`) };
});
vi.mock("../middleware/auth", () => ({
  requireAuth: async (request: FastifyRequest) => {
    (request as FastifyRequest & { user?: unknown }).user = {
      userId: "u-1", username: "knaoxtest", isAdmin: viewer.isAdmin, session: "personal",
    };
  },
  requireAdmin: async () => {},
  requirePersonalAdmin: async () => {},
}));

import { DATA_DIR, saveInstalled } from "../services/pluginManager";
import { resetDeclaredCapabilitiesForTests } from "../serverCapabilities/declaredCapabilities";
import { pluginRoutes } from "./plugins";

const PAGE = { path: "/vigie", labels: { fr: "Demandes" } };
const ADMIN = { path: "/admin/plugins/vigie", admin: true, labels: { fr: "Vigie" } };
const VIEWS = {
  contract: 1,
  pages: [
    { nav: "/vigie", view: "/views/requests" },
    { nav: "/admin/plugins/vigie", view: "/views/admin" },
    // Une page sans entrée de navigation n'existe pas.
    { nav: "/ailleurs", view: "/views/other" },
  ],
  imageHosts: ["image.tmdb.org", "image.tmdb.org"],
  generation: "/views/generation",
};

function install(manifest: Record<string, unknown>, enabled = true) {
  const dir = join(DATA_DIR, "vigie");
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "plugin.json"), JSON.stringify({ id: "vigie", navItems: [PAGE, ADMIN], ...manifest }));
  saveInstalled([{
    id: "44444444-4444-4444-8444-444444444444", pluginId: "vigie", sourceId: "local", name: "Vigie",
    version: "1.0.0", enabled: true, config: { enabled }, installedAt: "2026-11-30T00:00:00.000Z",
  }]);
}

async function active(): Promise<Array<Record<string, unknown>>> {
  const app = Fastify();
  await app.register(pluginRoutes, { prefix: "/api/plugins" });
  const response = await app.inject({ method: "GET", url: "/api/plugins/active" });
  await app.close();
  return response.json() as Array<Record<string, unknown>>;
}

beforeEach(() => {
  rmSync(DATA_DIR, { recursive: true, force: true });
  serverVersion.value = "1.50.0";
  viewer.isAdmin = true;
  resetDeclaredCapabilitiesForTests();
});
afterEach(() => {
  rmSync(DATA_DIR, { recursive: true, force: true });
  resetDeclaredCapabilitiesForTests();
});

describe("/api/plugins/active › views", () => {
  it("porte les pages de vue que la navigation montre, hôtes d'images sans doublon", async () => {
    install({ views: VIEWS });
    const [plugin] = await active();
    expect(plugin?.views).toEqual({
      contract: 1,
      pages: [
        { nav: "/vigie", view: "/views/requests" },
        { nav: "/admin/plugins/vigie", view: "/views/admin" },
      ],
      imageHosts: ["image.tmdb.org"],
      generation: "/views/generation",
    });
  });

  it("un compte qui n'administre pas ne reçoit pas la page d'administration", async () => {
    viewer.isAdmin = false;
    install({ views: VIEWS });
    const [plugin] = await active();
    expect(plugin?.views).toEqual(expect.objectContaining({ pages: [{ nav: "/vigie", view: "/views/requests" }] }));
  });

  it("une extension éteinte ne garde que sa page d'administration, pour un administrateur", async () => {
    install({ views: VIEWS }, false);
    const [plugin] = await active();
    expect(plugin?.views).toEqual(expect.objectContaining({ pages: [{ nav: "/admin/plugins/vigie", view: "/views/admin" }] }));
    viewer.isAdmin = false;
    const [hidden] = await active();
    expect(hidden).not.toHaveProperty("views");
  });

  it("sans bloc lisible (contrat inconnu, aucune page), rien", async () => {
    install({ views: { ...VIEWS, contract: 2 } });
    expect((await active())[0]).not.toHaveProperty("views");
    install({});
    expect((await active())[0]).not.toHaveProperty("views");
  });

  it("un serveur d'avant la capacité (1.43.0) n'en dit rien", async () => {
    serverVersion.value = "1.43.0";
    resetDeclaredCapabilitiesForTests();
    install({ views: VIEWS });
    expect((await active())[0]).not.toHaveProperty("views");
  });
});
