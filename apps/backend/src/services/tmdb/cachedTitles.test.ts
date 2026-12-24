import { DatabaseSync } from "node:sqlite";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";

/** Une vraie base SQLite en mémoire : c'est le SQL qui réduit la fiche, c'est lui qu'on éprouve. */
const db = new DatabaseSync(":memory:");
vi.mock("../db", () => ({
  getPrisma: () => ({ $queryRawUnsafe: async (sql: string, ...params: string[]) => db.prepare(sql).all(...params) }),
}));
vi.mock("./providerNormalize", async (load) => ({ ...(await load<typeof import("./providerNormalize")>()), watchRegion: () => "FR" }));

import { readCachedTitles } from "./cachedTitles";
import { normalize } from "./titlePayload";
import type { RawTmdbTitle } from "./titlePayload";

const FULL = {
  id: 603, title: "Matrix", overview: "x".repeat(500), genres: [{ id: 28, name: "Action" }], keywords: { keywords: [{ id: 1, name: "hacker" }] },
  credits: {
    cast: [7, 2, 0, 1, 4, 3].map((order) => ({ id: 100 + order, name: `Rôle ${order}`, order, profile_path: `/${order}.jpg`, character: "?" })),
    crew: [{ id: 9, name: "Monteuse", job: "Editor" }, { id: 10, name: "Réalisatrice", job: "Director" }],
  },
  release_date: "1999-03-31", original_language: "en", origin_country: ["US"], runtime: 136, vote_average: 8.2, vote_count: 25000,
  "watch/providers": { results: { FR: { flatrate: [{ provider_id: 8, provider_name: "Netflix", logo_path: "/n.png" }] }, US: { flatrate: [{ provider_id: 1 }] } } },
  recommendations: { results: [{ id: 604, media_type: "movie" }] }, belongs_to_collection: { id: 2344, name: "Matrix" }, adult: false,
};
/** Une fiche d'avant : ni plateformes, ni voisins, ni saga. */
const OLD = { id: 1396, name: "Breaking Bad", genres: [], created_by: [{ id: 66633, name: "Créateur" }], first_air_date: "2008-01-20", number_of_episodes: 62 };

beforeAll(() => {
  db.exec(`CREATE TABLE tmdb_meta_cache ("mediaType" TEXT, "tmdbId" INTEGER, payload TEXT, "expiresAt" INTEGER, PRIMARY KEY ("mediaType", "tmdbId"))`);
  const put = db.prepare("INSERT INTO tmdb_meta_cache VALUES (?, ?, ?, ?)");
  put.run("movie", 603, JSON.stringify(FULL), 42);
  put.run("tv", 1396, JSON.stringify(OLD), 43);
  put.run("movie", 1, "{pas du json", 44);
});
afterAll(() => db.close());

describe("lecture réduite des fiches TMDB", () => {
  it("rend la même fiche normalisée que la fiche entière", async () => {
    const rows = await readCachedTitles([{ mediaType: "movie", tmdbId: 603 }, { mediaType: "tv", tmdbId: 1396 }]);
    const of = (type: string) => rows.find((r) => r.mediaType === type)!;
    expect(normalize("movie", of("movie").raw)).toEqual(normalize("movie", FULL as unknown as RawTmdbTitle));
    expect(normalize("tv", of("tv").raw)).toEqual(normalize("tv", OLD as unknown as RawTmdbTitle));
    expect(of("movie").expiresAt).toBe(42);
  });

  it("garde l'âge d'une fiche : ce qu'elle n'a jamais porté reste absent, pas vide", async () => {
    const [old] = await readCachedTitles([{ mediaType: "tv", tmdbId: 1396 }]);
    expect(normalize("tv", old.raw).providers).toBeNull();
    expect(normalize("tv", old.raw).recommendations).toBeNull();
  });

  it("saute une ligne illisible et une fiche absente", async () => {
    expect(await readCachedTitles([{ mediaType: "movie", tmdbId: 1 }, { mediaType: "movie", tmdbId: 2 }])).toEqual([]);
    expect(await readCachedTitles([])).toEqual([]);
  });
});
