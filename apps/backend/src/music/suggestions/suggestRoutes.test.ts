/**
 * `POST /api/music/suggestions` : la capacité absente → aucune route ; un corps mal formé → 400 ; une demande
 * valide part au service avec ses bornes (5 par défaut, 20 au plus).
 */

import Fastify from "fastify";
import { beforeEach, describe, expect, it, vi } from "vitest";

const state = vi.hoisted(() => ({ declared: true, asks: [] as Record<string, unknown>[] }));

vi.mock("../routes/requestView", () => ({
  userOf: () => ({ userId: "1".repeat(32), username: "u", isAdmin: false }),
  viewOf: async () => ({ userId: "1".repeat(32), access: { mode: "all", libraryId: "lib" }, favorites: new Set() }),
}));
vi.mock("../../serverCapabilities/declaredCapabilities", () => ({ isCapabilityDeclared: () => state.declared }));
vi.mock("./suggestService", () => ({
  suggestTracks: async (ask: Record<string, unknown>) => {
    state.asks.push(ask);
    return { tracks: [], library: 0, external: 0 };
  },
}));

import { musicSuggestionRoutes } from "./suggestRoutes";

async function post(payload: unknown) {
  const app = Fastify();
  await app.register(async (scope) => musicSuggestionRoutes(scope), { prefix: "/api/music" });
  const res = await app.inject({ method: "POST", url: "/api/music/suggestions", payload: payload as object });
  await app.close();
  return res;
}

beforeEach(() => {
  state.declared = true;
  state.asks = [];
});

describe("POST /api/music/suggestions", () => {
  it("un serveur qui ne déclare pas la capacité n'a pas la route", async () => {
    state.declared = false;
    const res = await post({ seeds: [] });
    expect(res.statusCode).toBe(404);
    expect(res.json()).toEqual({ error: "not_available" });
    expect(state.asks).toEqual([]);
  });

  it("refuse un corps mal formé", async () => {
    for (const body of [{}, { seeds: "jf:abc" }, { seeds: ["pas-une-clé"] }, { seeds: [], count: 0 }, { seeds: [], count: 1.5 }, { seeds: [], exclude: [3] }, { seeds: [], playlistId: "../x" }]) {
      expect((await post(body)).statusCode, JSON.stringify(body)).toBe(400);
    }
    expect(state.asks).toEqual([]);
  });

  it("une demande valide : cinq titres par défaut, vingt au plus, la playlist nommée", async () => {
    const res = await post({ seeds: ["jf:" + "a".repeat(32), "ext:fournisseur:t1"] });
    expect(res.statusCode).toBe(200);
    expect(res.headers["cache-control"]).toBe("private, no-store");
    expect(state.asks[0]).toMatchObject({ purpose: "continue", seeds: ["jf:" + "a".repeat(32), "ext:fournisseur:t1"], exclude: [], count: 5, playlistId: null });
    await post({ seeds: [], count: 500, playlistId: "c".repeat(32), exclude: ["jf:" + "b".repeat(32)] });
    expect(state.asks[1]).toMatchObject({ count: 20, playlistId: "c".repeat(32), exclude: ["jf:" + "b".repeat(32)] });
  });
});
