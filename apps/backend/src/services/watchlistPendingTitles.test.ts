/**
 * Les titres à la demande d'un compte, décrits pour leur carte : l'ordre, la langue, les droits, et un titre dont le
 * serveur n'a pas encore la fiche.
 */

import { beforeEach, describe, expect, it, vi } from "vitest";

const pending: Array<{ jellyfinUserId: string; mediaType: string; tmdbId: number; flag: string; createdAt: Date }> = [];
const likes: Array<{ jellyfinUserId: string; mediaType: string; tmdbId: number; createdAt: Date }> = [];
const cached = new Map<string, unknown>();
const remote = new Map<string, unknown>();
const hidden = new Set<string>();
const crawled: string[] = [];
const fetched: string[] = [];

vi.mock("./db", () => ({
  getPrisma: () => ({
    watchlistPending: {
      findMany: async ({ where }: { where: { jellyfinUserId: string; flag: string } }) =>
        pending.filter((r) => r.jellyfinUserId === where.jellyfinUserId && r.flag === where.flag),
    },
    userLike: {
      findMany: async ({ where }: { where: { jellyfinUserId: string } }) => likes.filter((r) => r.jellyfinUserId === where.jellyfinUserId),
    },
  }),
}));
vi.mock("./tmdb/metaCache", () => ({
  metaKey: (mediaType: string, tmdbId: number) => `${mediaType}:${tmdbId}`,
  getCachedMetaMany: async (refs: Array<{ mediaType: string; tmdbId: number }>) =>
    new Map(refs.flatMap((r) => (cached.has(`${r.mediaType}:${r.tmdbId}`) ? [[`${r.mediaType}:${r.tmdbId}`, cached.get(`${r.mediaType}:${r.tmdbId}`)]] : []))),
  getTitleMeta: async (mediaType: string, tmdbId: number) => {
    fetched.push(`${mediaType}:${tmdbId}`);
    return remote.get(`${mediaType}:${tmdbId}`) ?? null;
  },
}));
vi.mock("./reco/metaCrawler", () => ({
  enqueueCrawl: (targets: Array<{ mediaType: string; tmdbId: number }>) => crawled.push(...targets.map((t) => `${t.mediaType}:${t.tmdbId}`)),
}));
vi.mock("./reco/recoRights", () => ({
  filterByRights: async (_user: string, refs: Array<{ mediaType: string; tmdbId: number }>) => refs.filter((r) => !hidden.has(`${r.mediaType}:${r.tmdbId}`)),
}));
const readable = { rights: true };
vi.mock("./search/libraryRights", () => ({ libraryRightsFor: async () => (readable.rights ? {} : null) }));
vi.mock("./watchlistPending", () => ({}));

import { pendingTitles } from "./watchlistPendingTitles";

const at = (day: number) => new Date(Date.UTC(2026, 11, day));
const matrix = {
  title: "The Matrix", year: 1999, posterPath: "/m.jpg", backdropPath: "/b.jpg", voteAverage: 8.2, runtimeMinutes: 136,
  genres: [{ id: 28, name: "Action" }, { id: 878, name: "Science Fiction" }, { id: 999_999, name: "?" }],
  localTitles: { "fr-FR": "Matrix" },
};

beforeEach(() => {
  for (const list of [pending, likes, crawled, fetched]) list.length = 0;
  for (const known of [cached, remote, hidden]) known.clear();
  readable.rights = true;
});

describe("les titres à la demande", () => {
  it("se disent dans la langue demandée, du dernier gardé au plus ancien", async () => {
    pending.push(
      { jellyfinUserId: "u1", mediaType: "movie", tmdbId: 603, flag: "watchlist", createdAt: at(1) },
      { jellyfinUserId: "u1", mediaType: "tv", tmdbId: 1399, flag: "watchlist", createdAt: at(9) },
      { jellyfinUserId: "u2", mediaType: "movie", tmdbId: 1, flag: "watchlist", createdAt: at(9) },
      { jellyfinUserId: "u1", mediaType: "movie", tmdbId: 2, flag: "favorite", createdAt: at(9) }
    );
    cached.set("movie:603", matrix);
    cached.set("tv:1399", { title: "Game of Thrones", year: 2011, genres: [], runtimeMinutes: 60, posterPath: null, backdropPath: null, voteAverage: 0 });
    const { titles } = (await pendingTitles("u1", "watchlist", "fr"))!;
    expect(titles.map((t) => t.key)).toEqual(["tv:1399", "movie:603"]);
    expect(titles[1]).toEqual({
      key: "movie:603", mediaType: "movie", tmdbId: 603, title: "Matrix", year: 1999, posterPath: "/m.jpg", backdropPath: "/b.jpg",
      voteAverage: 8.2, genres: ["Action", "Science-fiction"], runtimeMinutes: 136, addedAt: at(1).getTime(),
    });
    // Une série n'a pas de durée, un zéro n'est pas une note.
    expect(titles[0]).toMatchObject({ title: "Game of Thrones", runtimeMinutes: null, voteAverage: null });
    const english = await pendingTitles("u1", "watchlist", "en");
    expect(english!.titles[1]).toMatchObject({ title: "The Matrix", genres: ["Action", "Science Fiction"] });
    expect(fetched).toEqual([]);
  });

  it("J'aime mêle les cœurs en attente et les likes du catalogue, chacun une fois", async () => {
    pending.push({ jellyfinUserId: "u1", mediaType: "tv", tmdbId: 1399, flag: "favorite", createdAt: at(3) });
    likes.push(
      { jellyfinUserId: "u1", mediaType: "series", tmdbId: 1399, createdAt: at(3) },
      { jellyfinUserId: "u1", mediaType: "movie", tmdbId: 603, createdAt: at(5) }
    );
    cached.set("movie:603", matrix);
    const { titles } = (await pendingTitles("u1", "favorite", "fr"))!;
    expect(titles.map((t) => t.key)).toEqual(["movie:603", "tv:1399"]);
  });

  it("un titre sans fiche s'apprend, le reste part au crawler ; il est là quand même, sans nom", async () => {
    for (let id = 1; id <= 15; id++) pending.push({ jellyfinUserId: "u1", mediaType: "movie", tmdbId: id, flag: "watchlist", createdAt: at(id) });
    remote.set("movie:15", { ...matrix, title: "Quinze", localTitles: undefined });
    const { titles } = (await pendingTitles("u1", "watchlist", "fr"))!;
    expect(titles).toHaveLength(15);
    expect(titles[0]).toMatchObject({ key: "movie:15", title: "Quinze" });
    expect(titles[1]).toMatchObject({ key: "movie:14", title: null, posterPath: null });
    expect(fetched).toHaveLength(12);
    expect(crawled).toEqual(["movie:3", "movie:2", "movie:1"]);
  });

  it("un titre que les droits du compte cachent n'est pas dit", async () => {
    pending.push({ jellyfinUserId: "u1", mediaType: "movie", tmdbId: 603, flag: "watchlist", createdAt: at(1) });
    cached.set("movie:603", matrix);
    hidden.add("movie:603");
    expect(await pendingTitles("u1", "watchlist", "fr")).toEqual({ titles: [] });
  });

  it("des droits illisibles ne font pas une liste vide ; une liste vide le reste", async () => {
    readable.rights = false;
    expect(await pendingTitles("u1", "watchlist", "fr")).toEqual({ titles: [] });
    pending.push({ jellyfinUserId: "u1", mediaType: "movie", tmdbId: 603, flag: "watchlist", createdAt: at(1) });
    expect(await pendingTitles("u1", "watchlist", "fr")).toBeNull();
  });
});
