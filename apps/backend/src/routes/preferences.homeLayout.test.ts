/**
 * GET/PUT /api/preferences/home-layout : le catalogue des rangées suit les
 * capacités du serveur, le défaut d'un compte sans ligne en découle, le PUT
 * accepte toute clé connue quel que soit l'état des capacités, et une ligne
 * illisible retombe sur le catalogue. Prisma en Map mémoire, auth réelle
 * contre un faux /Users/Me (motif preferences.playback.test.ts).
 */

import { existsSync, readFileSync } from "fs";
import { dirname, join } from "path";
import Fastify from "fastify";
import { ZodError } from "zod";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

interface FakeRow extends Record<string, unknown> {
  jellyfinUserId: string;
}
const rows = new Map<string, FakeRow>();
const caps = vi.hoisted(() => ({ tmdb: true, seerr: null as { url: string } | null }));
const ws = vi.hoisted(() => ({ sendToUser: vi.fn() }));
/** Le faux Jellyfin des titres : ceux que le compte voit, et Jellyfin muet. */
const jf = vi.hoisted(() => ({ visible: new Set<string>(), down: false, itemsCalls: 0 }));

vi.mock("../services/configStore", () => ({
  getJellyfinUrl: () => "http://jf.test",
  getJellyfinApiKey: () => "cle-banc",
}));
vi.mock("../services/jwt", () => ({
  verifyImpersonationToken: async () => null,
  verifyDeviceToken: async () => null,
  hashToken: (value: string) => value,
}));
vi.mock("../services/tmdb/client", () => ({ tmdbConfigured: () => caps.tmdb }));
vi.mock("../services/wsManager", () => ({
  sendToUser: (...args: unknown[]) => ws.sendToUser(...args),
}));
vi.mock("../services/seerConfig", () => ({ getSeerrConfig: () => caps.seerr }));
vi.mock("../services/db", () => ({
  hasPrisma: () => true,
  getPrisma: () => ({
    homeLayout: {
      findUnique: async (args: { where: { jellyfinUserId: string } }) =>
        rows.get(args.where.jellyfinUserId) ?? null,
      upsert: async (args: {
        where: { jellyfinUserId: string };
        create: FakeRow;
        update: Record<string, unknown>;
      }) => {
        const existing = rows.get(args.where.jellyfinUserId);
        const row = existing ? { ...existing, ...args.update } : { ...args.create };
        rows.set(args.where.jellyfinUserId, row);
        return row;
      },
    },
  }),
}));

import { HERO_MODES, defaultHomeLayout, registerHomeLayoutRoutes } from "./preferences.homeLayout";
import { requireAuth } from "../middleware/auth";
import { homeRowCatalog } from "../services/homeRowCatalog";

beforeEach(() => {
  rows.clear();
  caps.tmdb = true;
  caps.seerr = null;
  ws.sendToUser.mockClear();
  jf.visible = new Set();
  jf.down = false;
  jf.itemsCalls = 0;
  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: RequestInfo | URL) => {
      const url = new URL(String(input));
      // Comme Jellyfin 10.11 : `/Items/{id}?userId=` rend la fiche d'un titre
      // visible au compte, 404 sinon (effacé, caché par ses droits) et 400 pour
      // un id qui n'est pas un GUID.
      const single = /^\/Items\/([^/]+)$/.exec(url.pathname);
      if (single) {
        jf.itemsCalls++;
        if (jf.down) throw new TypeError("fetch failed");
        const id = decodeURIComponent(single[1]).replace(/-/g, "").toLowerCase();
        if (!/^[0-9a-f]{32}$/.test(id)) return new Response("", { status: 400 });
        const seen = url.searchParams.get("userId") === "u1" && jf.visible.has(id);
        return seen ? new Response(JSON.stringify({ Id: id }), { status: 200 }) : new Response("", { status: 404 });
      }
      if (String(input).includes("/Users/Me")) {
        return new Response(
          JSON.stringify({ Id: "u1", Name: "banc", Policy: { IsAdministrator: false } }),
          { status: 200 },
        );
      }
      return new Response("{}", { status: 404 });
    }),
  );
});

afterEach(() => {
  vi.unstubAllGlobals();
});

async function makeApp() {
  const app = Fastify();
  app.setErrorHandler((err: unknown, _req, reply) => {
    if (err instanceof ZodError) {
      return reply.status(400).send({ message: "Validation error" });
    }
    const message = err instanceof Error ? err.message : "Erreur";
    return reply.status(500).send({ message });
  });
  await app.register(async (scope) => {
    scope.addHook("preHandler", requireAuth);
    registerHomeLayoutRoutes(scope);
  }, { prefix: "/api/preferences" });
  return app;
}

function repoRoot(): string {
  let folder = process.cwd();
  while (!existsSync(join(folder, "pnpm-workspace.yaml"))) {
    const parent = dirname(folder);
    if (parent === folder) throw new Error("racine du dépôt introuvable");
    folder = parent;
  }
  return folder;
}

const headers = { "x-emby-token": "jeton-banc" };
const URL_PATH = "/api/preferences/home-layout";
/** Le catalogue d'un serveur avec clé TMDB et sans Vigie — l'état des tests. */
const FULL = homeRowCatalog({ tmdb: true, vigie: false });

const layoutWith = (layoutRows: Array<{ key: string; enabled: boolean }>) => ({
  heroMode: "resume",
  heroFixedItemId: null,
  rows: layoutRows,
  cardDensity: "normal",
});

describe("GET/PUT /api/preferences/home-layout", () => {
  it("refuse sans jeton", async () => {
    const app = await makeApp();
    const response = await app.inject({ method: "GET", url: URL_PATH });
    expect(response.statusCode).toBe(401);
    await app.close();
  });

  it("sans ligne : le défaut EST le catalogue, stored=false, héros reco", async () => {
    const app = await makeApp();
    const response = await app.inject({ method: "GET", url: URL_PATH, headers });
    expect(response.statusCode).toBe(200);
    expect(response.json()).toEqual({ stored: false, layout: defaultHomeLayout(FULL), catalog: FULL });
    expect(response.json().layout.heroMode).toBe("reco");
    await app.close();
  });

  it("sans clé TMDB : le catalogue se réduit aux génériques, actives d'entrée", async () => {
    caps.tmdb = false;
    const app = await makeApp();
    const { catalog, layout } = (await app.inject({ method: "GET", url: URL_PATH, headers })).json();
    expect(catalog.map((r: { key: string }) => r.key)).toEqual([
      "resume", "nextUp", "watched", "watchlist", "favorites", "reco:serverPulse", "reco:bestOfLibrary",
    ]);
    expect(layout.rows.find((r: { key: string }) => r.key === "reco:serverPulse").enabled).toBe(true);
    await app.close();
  });

  it("PUT avec favoris et rangées globales, puis GET : aller-retour, catalogue joint", async () => {
    const app = await makeApp();
    const payload = layoutWith([
      { key: "resume", enabled: true },
      { key: "favorites", enabled: true },
      { key: "reco:trending", enabled: true },
      { key: "reco:serverPulse", enabled: false },
      { key: "reco:bestOfLibrary", enabled: true },
      { key: "library:abc-123", enabled: true },
    ]);
    const written = await app.inject({ method: "PUT", url: URL_PATH, headers, payload });
    expect(written.statusCode).toBe(200);
    expect(written.json()).toEqual({ ok: true });

    const readBack = (await app.inject({ method: "GET", url: URL_PATH, headers })).json();
    expect(readBack).toEqual({ stored: true, layout: payload, catalog: FULL });
    await app.close();
  });

  it("un PUT prévient les autres appareils du compte, jamais l'auteur", async () => {
    const app = await makeApp();
    const payload = layoutWith([{ key: "resume", enabled: true }]);
    expect((await app.inject({ method: "PUT", url: URL_PATH, headers, payload })).statusCode).toBe(200);
    // hashToken est l'identité dans ce banc : le hash exclu EST le jeton envoyé.
    expect(ws.sendToUser).toHaveBeenCalledTimes(1);
    expect(ws.sendToUser).toHaveBeenCalledWith(
      "u1",
      { type: "preferences:update", scope: "home-layout" },
      { exceptTokenHash: "jeton-banc" },
    );
    await app.close();
  });

  it("PUT « Pour vous » sans clé TMDB : accepté — la mise en page survit aux capacités", async () => {
    caps.tmdb = false;
    const app = await makeApp();
    const payload = layoutWith([{ key: "reco:forYou", enabled: true }]);
    expect((await app.inject({ method: "PUT", url: URL_PATH, headers, payload })).statusCode).toBe(200);
    const readBack = (await app.inject({ method: "GET", url: URL_PATH, headers })).json();
    expect(readBack.layout.rows).toEqual(payload.rows);
    expect(readBack.catalog.map((r: { key: string }) => r.key)).not.toContain("reco:forYou");
    await app.close();
  });

  it("PUT « Pour vous — Films » et « — Séries » : acceptés et relus tels quels", async () => {
    const app = await makeApp();
    for (const heroMode of ["recoMovies", "recoSeries"]) {
      const payload = { ...layoutWith([{ key: "resume", enabled: true }]), heroMode };
      expect((await app.inject({ method: "PUT", url: URL_PATH, headers, payload })).statusCode).toBe(200);
      expect((await app.inject({ method: "GET", url: URL_PATH, headers })).json().layout.heroMode).toBe(heroMode);
    }
    await app.close();
  });

  it("PUT avec une source de bandeau inconnue : 400, rien n'est écrit", async () => {
    const app = await makeApp();
    const payload = { ...layoutWith([{ key: "resume", enabled: true }]), heroMode: "recoAnime" };
    expect((await app.inject({ method: "PUT", url: URL_PATH, headers, payload })).statusCode).toBe(400);
    expect(rows.size).toBe(0);
    await app.close();
  });

  it("les sources du bandeau sont celles de shared (`HERO_MODES`), dans le même ordre", () => {
    const shared = readFileSync(join(repoRoot(), "packages/shared/src/hero/heroModes.ts"), "utf8");
    const literal = /export const HERO_MODES = \[([^\]]*)\] as const;/.exec(shared)?.[1] ?? "";
    expect(literal.split(",").map((value) => value.trim().replace(/"/g, ""))).toEqual([...HERO_MODES]);
  });

  it("PUT avec une clé inconnue : 400, rien n'est écrit, personne n'est prévenu", async () => {
    const app = await makeApp();
    const payload = layoutWith([{ key: "reco:banana", enabled: true }]);
    expect((await app.inject({ method: "PUT", url: URL_PATH, headers, payload })).statusCode).toBe(400);
    expect(rows.size).toBe(0);
    expect(ws.sendToUser).not.toHaveBeenCalled();
    await app.close();
  });

  it("une ligne illisible retombe sur le catalogue, les autres champs restent", async () => {
    rows.set("u1", {
      jellyfinUserId: "u1",
      heroMode: "resume",
      heroFixedItemId: null,
      rows: "{pas du json",
      cardDensity: "large",
    });
    const app = await makeApp();
    const readBack = (await app.inject({ method: "GET", url: URL_PATH, headers })).json();
    expect(readBack).toEqual({
      stored: true,
      layout: { heroMode: "resume", heroFixedItemId: null, rows: FULL, cardDensity: "large" },
      catalog: FULL,
    });
    await app.close();
  });

  describe("titre fixe du héros", () => {
    const FIXED = "0123456789abcdef0123456789abcdef";
    const fixedRow = (id: string) => ({
      jellyfinUserId: "u1",
      heroMode: "fixed",
      heroFixedItemId: id,
      rows: "[]",
      cardDensity: "normal",
    });

    it("effacé de Jellyfin ou caché au compte : servi en « reprise », rien n'est réécrit", async () => {
      rows.set("u1", fixedRow(FIXED));
      const app = await makeApp();
      const body = (await app.inject({ method: "GET", url: URL_PATH, headers })).json();
      expect(body.layout.heroMode).toBe("resume");
      expect(body.layout.heroFixedItemId).toBe(FIXED);
      expect(body.heroFixedMissing).toBe(true);
      expect(rows.get("u1")?.heroMode).toBe("fixed");
      await app.close();
    });

    it("présent (tirets ou non) : servi tel quel", async () => {
      jf.visible.add(FIXED);
      rows.set("u1", fixedRow("01234567-89ab-cdef-0123-456789abcdef"));
      const app = await makeApp();
      const body = (await app.inject({ method: "GET", url: URL_PATH, headers })).json();
      expect(body.layout.heroMode).toBe("fixed");
      expect(body.heroFixedMissing).toBeUndefined();
      await app.close();
    });

    it("un id qui n'est pas un GUID ne passe pas pour présent (Jellyfin ignore alors le filtre)", async () => {
      rows.set("u1", fixedRow("pas-un-guid"));
      const app = await makeApp();
      expect((await app.inject({ method: "GET", url: URL_PATH, headers })).json().layout.heroMode).toBe("resume");
      await app.close();
    });

    it("Jellyfin muet : on ne décide rien, le choix est servi", async () => {
      jf.down = true;
      rows.set("u1", fixedRow(FIXED));
      const app = await makeApp();
      expect((await app.inject({ method: "GET", url: URL_PATH, headers })).json().layout.heroMode).toBe("fixed");
      await app.close();
    });

    it("un autre mode ne coûte aucune requête à Jellyfin", async () => {
      rows.set("u1", { ...fixedRow(FIXED), heroMode: "reco" });
      const app = await makeApp();
      expect((await app.inject({ method: "GET", url: URL_PATH, headers })).json().layout.heroMode).toBe("reco");
      expect(jf.itemsCalls).toBe(0);
      await app.close();
    });
  });
});

describe("les rangées d'extension (capacité `home.extensionRows`)", () => {
  const extensionRows = [{ key: "extension:recettes", enabled: false, after: "resume" }];
  const put = (app: Awaited<ReturnType<typeof makeApp>>, payload: unknown) =>
    app.inject({ method: "PUT", url: URL_PATH, headers, payload: payload as object });
  const read = async (app: Awaited<ReturnType<typeof makeApp>>) =>
    (await app.inject({ method: "GET", url: URL_PATH, headers })).json();

  it("se gardent à part de `rows`, jamais dans le catalogue", async () => {
    const app = await makeApp();
    const layout = layoutWith([{ key: "resume", enabled: true }]);
    expect((await put(app, { ...layout, extensionRows })).statusCode).toBe(200);
    const answer = await read(app);
    expect(answer.layout.extensionRows).toEqual(extensionRows);
    expect(answer.layout.rows).toEqual(layout.rows);
    expect(answer.catalog).toEqual(FULL);
  });

  it("restent quand un client d'avant réécrit la mise en page sans elles", async () => {
    const app = await makeApp();
    await put(app, { ...layoutWith([{ key: "resume", enabled: true }]), extensionRows });
    expect((await put(app, layoutWith([{ key: "watchlist", enabled: true }]))).statusCode).toBe(200);
    const answer = await read(app);
    expect(answer.layout.rows).toEqual([{ key: "watchlist", enabled: true }]);
    expect(answer.layout.extensionRows).toEqual(extensionRows);
  });

  it("s'oublient par une liste vide ; un compte qui n'en a pas n'en dit rien", async () => {
    const app = await makeApp();
    await put(app, { ...layoutWith([{ key: "resume", enabled: true }]), extensionRows });
    await put(app, { ...layoutWith([{ key: "resume", enabled: true }]), extensionRows: [] });
    expect((await read(app)).layout).not.toHaveProperty("extensionRows");
  });

  it("refuse une clé qui n'est pas celle d'une extension, et la leur dans `rows`", async () => {
    const app = await makeApp();
    const layout = layoutWith([{ key: "resume", enabled: true }]);
    const wrong = [{ key: "resume", enabled: true, after: null }];
    expect((await put(app, { ...layout, extensionRows: wrong })).statusCode).toBe(400);
    expect((await put(app, layoutWith([{ key: "extension:recettes", enabled: true }]))).statusCode).toBe(400);
  });
});
