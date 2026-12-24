import { beforeEach, describe, expect, it, vi } from "vitest";
import type { PoolPayload } from "./generationJob";
import type { Candidate } from "./scoring/strategy";
import type { TitleRef } from "./titleRefs";

const state = vi.hoisted(() => ({
  ctx: "ready",
  pool: null as unknown,
  hidden: new Set<string>(),
  metas: new Map<string, unknown>(),
  crawled: [] as unknown[],
  fetched: [] as number[],
  scored: 0,
  noted: 0,
}));

vi.mock("../db", () => ({ getPrisma: () => ({ tasteProfile: { findUnique: async () => ({ anchors: "[]" }) } }) }));
vi.mock("./impressions", () => ({ noteServedRows: () => void state.noted++ }));
vi.mock("./idfStore", () => ({ idfLoadedAt: () => 1, loadIdfFromDb: async () => undefined }));
vi.mock("./metaCrawler", () => ({ enqueueCrawl: (targets: unknown[]) => state.crawled.push(...targets) }));
vi.mock("./serveContext", () => ({
  serveContext: async () => ({ state: state.ctx, profileComputedAt: "p", profile: { facets: {}, signalCount: 1000 } }),
}));
vi.mock("./generationJob", () => ({ poolStatus: async () => ({}), readPool: async () => state.pool }));
vi.mock("./recoRights", () => ({
  rightsFilterFor: async () => (item: { mediaType: string; tmdbId: number }) => !state.hidden.has(`${item.mediaType}:${item.tmdbId}`),
}));
vi.mock("./candidates/libraryMemo", () => ({
  getLibraryIndexMemo: async () => {
    const entry = {
      itemId: "a".repeat(32), name: "Chez moi", key: "movie:900", mediaType: "movie", tmdbId: 900,
      communityRating: 9, Genres: [], Studios: [],
    };
    return { entries: [entry], byKey: new Map([[entry.key, entry]]) };
  },
}));
vi.mock("../tmdb/metaCache", () => ({
  metaKey: (mediaType: string, id: number) => `${mediaType}:${id}`,
  getCachedMetaMany: async (refs: Array<{ mediaType: string; tmdbId: number }>) =>
    new Map(refs.map((r) => `${r.mediaType}:${r.tmdbId}`).filter((k) => state.metas.has(k)).map((k) => [k, state.metas.get(k)])),
  getTitleMeta: async (_: string, id: number) => {
    state.fetched.push(id);
    return null;
  },
}));
// Une stratégie qui note par la note du titre : c'est la PLACE dans le pool qui s'éprouve ici.
vi.mock("./poolTaste", () => ({
  applyNeighborSupport: () => undefined,
  preparePoolTaste: async () => ({
    anchors: [], facetsOf: () => null,
    strategy: {
      id: "t",
      score: (_: unknown, c: Candidate) => {
        state.scored++;
        return { total: c.voteAverage ?? 0, relevance: 1, topContributors: [] };
      },
    },
  }),
}));

import { matchTitles } from "./titleMatches";

const entry = (tmdbId: number, total: number, match: number) => ({
  candidate: { key: `movie:${tmdbId}`, facets: [], voteAverage: null, voteCount: null },
  breakdown: { total, relevance: 1, topContributors: [] },
  match,
});
let generation = 0;
const pool = () =>
  ({ generatedAt: String(++generation), entries: [entry(1, 8, 95), entry(2, 6, 73), entry(3, 4, 50)], labels: {} }) as unknown as PoolPayload;
const meta = (tmdbId: number, voteAverage: number) => ({
  mediaType: "movie", tmdbId, title: `t${tmdbId}`, voteAverage, voteCount: 100, year: 2000,
  genres: [], keywords: [], directors: [], topCast: [], studios: [], networks: [], recommendations: [],
});
const movie = (tmdbId: number): TitleRef => ({ ref: `movie:${tmdbId}`, mediaType: "movie", tmdbId });

beforeEach(() => {
  Object.assign(state, { ctx: "ready", pool: pool(), hidden: new Set(), metas: new Map(), crawled: [], fetched: [], scored: 0, noted: 0 });
});

describe("matchTitles", () => {
  it("un titre du pool garde la note de la page ; un titre hors du pool prend celle de sa place", async () => {
    state.metas.set("movie:10", meta(10, 9)).set("movie:11", meta(11, 5));
    const { state: engine, titles } = await matchTitles("u1", [movie(2), movie(10), movie(11)]);
    expect(engine).toBe("ready");
    expect(titles.map((t) => [t.title, t.match])).toEqual([["movie:2", 73], ["movie:10", 95], ["movie:11", 50]]);
  });

  it("un titre de la bibliothèque se demande par son identifiant, et se note même sans fiche TMDB", async () => {
    const { titles } = await matchTitles("u2", [{ ref: "x", itemId: "a".repeat(32) }, { ref: "y", itemId: "b".repeat(32) }]);
    expect(titles).toEqual([{ title: "x", match: 95 }]);
  });

  it("un titre que le compte n'a pas le droit de voir est absent", async () => {
    state.hidden.add("movie:2");
    const { titles } = await matchTitles("u3", [movie(1), movie(2)]);
    expect(titles.map((t) => t.title)).toEqual(["movie:1"]);
  });

  it("sans fiche en cache : une douzaine demandées à TMDB, le reste au crawler, aucune note inventée", async () => {
    const { titles } = await matchTitles("u4", Array.from({ length: 20 }, (_, i) => movie(100 + i)));
    expect(titles.every((t) => t.match === null)).toBe(true);
    expect(state.fetched).toHaveLength(12);
    expect(state.crawled).toHaveLength(8);
  });

  it("la même liste ne se recalcule pas tant que le pool n'a pas changé", async () => {
    state.metas.set("movie:10", meta(10, 9));
    await matchTitles("u5", [movie(10)]);
    await matchTitles("u5", [movie(10)]);
    expect(state.scored).toBe(1);
    state.pool = pool();
    await matchTitles("u5", [movie(10)]);
    expect(state.scored).toBe(2);
  });

  it("moteur coupé ou compte trop jeune : aucune note ; pool absent : rien d'inventé", async () => {
    for (const off of ["disabled", "cold"]) {
      state.ctx = off;
      expect(await matchTitles("u6", [movie(1)])).toEqual({ state: off, titles: [] });
    }
    state.ctx = "ready";
    state.pool = null;
    expect((await matchTitles("u6", [movie(1)])).titles).toEqual([{ title: "movie:1", match: null }]);
  });

  it("ne laisse aucune trace dans ce que la page a montré", async () => {
    await matchTitles("u7", [movie(1)]);
    expect(state.noted).toBe(0);
  });
});
