/**
 * La suggestion de titres : jamais un titre de la file, de la playlist nommée ni un titre refusé ; un compte sans
 * bibliothèque ne reçoit rien ; les titres d'une extension se mêlent (deux sur cinq) et ne doublent jamais un
 * titre que la bibliothèque propose ; une extension en panne ne casse rien.
 */

import { beforeEach, describe, expect, it, vi } from "vitest";
import type { MusicTrack } from "../contract/musicTypes";
import type { IndexRow } from "../index/indexTypes";

const state = vi.hoisted(() => ({
  rows: new Map<string, IndexRow>(),
  playlist: [] as string[],
  blockedKeys: [] as string[],
  blockedIdentities: [] as string[],
}));

function row(id: string, name: string, artist: string): IndexRow {
  return {
    id, kind: "track", name, sortName: name, albumId: `al-${artist}`, albumName: null, albumArtist: artist,
    artists: [{ id: `ar-${artist}`, name: artist, mbid: null }], year: null, trackNumber: null, discNumber: null, durationMs: 200_000,
    recordingMbid: null, releaseMbid: null, releaseGroupMbid: null, artistMbid: null, format: null, sizeBytes: null,
    normalizationGain: null, imageTag: null, childCount: null, dateCreated: null,
  };
}

const id = (n: number) => n.toString(16).padStart(32, "0");

vi.mock("../index/indexQueries", () => ({
  rowsByIds: async (ids: string[]) => new Map(ids.filter((i) => state.rows.has(i)).map((i) => [i, state.rows.get(i)!])),
}));
vi.mock("./suggestQueries", () => ({
  identityParts: async (ids: string[]) => ids.filter((i) => state.rows.has(i)).map((i) => ({ id: i, name: state.rows.get(i)!.name, artist: state.rows.get(i)!.artists[0]!.name })),
}));
vi.mock("./suggestLibrary", async () => {
  const { trackIdentity } = await import("./suggestRules");
  const candidate = (r: IndexRow, weight: number) => ({ item: r, key: `jf:${r.id}`, identity: trackIdentity(r.name, r.artists[0]?.name), artist: r.artists[0]?.id ?? null, album: r.albumId, weight });
  return { libraryCandidate: candidate, libraryCandidates: async () => [...state.rows.values()].map((r) => candidate(r, 1)) };
});
vi.mock("./blockStore", () => ({ blockedFor: async () => ({ keys: new Set(state.blockedKeys), identities: new Set(state.blockedIdentities) }) }));
vi.mock("../playlistMembers/playlistAccess", () => ({ playlistAccess: async () => ({ readerId: "u", playlist: {}, right: "owner" }) }));
vi.mock("../playlists/playlistJellyfin", () => ({ playlistEntries: async () => state.playlist.map((itemId) => ({ entryId: itemId, itemId, plays: { plays: 0, lastPlayedAt: null } })) }));
vi.mock("../view/viewContext", () => ({
  visibleRows: (_v: unknown, rows: Iterable<IndexRow>) => [...rows],
  tracksOf: async (_v: unknown, rows: IndexRow[]) => rows.map((r) => ({ key: `jf:${r.id}`, jellyfinId: r.id, external: null, title: r.name, artists: [{ name: r.artists[0]!.name, mbid: null, jellyfinId: null }] })),
}));
vi.mock("./suggestExternal", () => ({ externalSuggestions: async () => ({ tracks: [], inLibrary: [] }) }));

import { trackIdentity } from "./suggestRules";
import { suggestTracks, type SuggestAsk } from "./suggestService";

const VIEW = { userId: "u", access: { mode: "all" as const, libraryId: "lib" }, favorites: new Set<string>() };
const USER = { userId: "u", username: "u", isAdmin: false };

function ext(n: number, title: string, artist: string): MusicTrack {
  return { key: `ext:fournisseur:t${n}`, jellyfinId: null, external: { pluginId: "fournisseur", id: `t${n}` }, title, artists: [{ name: artist, mbid: null, jellyfinId: null }] } as MusicTrack;
}

function ask(over: Partial<SuggestAsk> = {}): SuggestAsk {
  return { view: VIEW, user: USER, purpose: "continue", seeds: [], exclude: [], count: 5, playlistId: null, ...over };
}

beforeEach(() => {
  state.rows = new Map(Array.from({ length: 30 }, (_, i) => [id(i + 1), row(id(i + 1), `Titre ${i + 1}`, `Artiste ${i % 10}`)]));
  state.playlist = [];
  state.blockedKeys = [];
  state.blockedIdentities = [];
});

describe("suggestions de titres", () => {
  it("cinq titres lisibles, jamais un titre de la file (graines et exclusions)", async () => {
    const seeds = [1, 2, 3].map((n) => `jf:${id(n)}`);
    const exclude = [4, 5, 6, 7, 8].map((n) => `jf:${id(n)}`);
    for (let i = 0; i < 20; i++) {
      const out = await suggestTracks(ask({ seeds, exclude }));
      expect(out.tracks).toHaveLength(5);
      expect(out).toMatchObject({ library: 5, external: 0 });
      for (const track of out.tracks) expect([...seeds, ...exclude]).not.toContain(track.key);
      expect(new Set(out.tracks.map((t) => t.key)).size).toBe(5);
    }
  });

  it("la playlist nommée est écartée en entier, même ce que la file ne porte pas", async () => {
    state.playlist = Array.from({ length: 27 }, (_, i) => id(i + 1));
    const out = await suggestTracks(ask({ seeds: [`jf:${id(1)}`], playlistId: "c".repeat(32) }));
    expect(out.tracks.map((t) => t.key).sort()).toEqual([`jf:${id(28)}`, `jf:${id(29)}`, `jf:${id(30)}`]);
  });

  it("une autre parution d'un titre de la file n'est pas proposée", async () => {
    state.rows.set(id(99), row(id(99), "Titre 1 (Remastered)", "Artiste 0"));
    for (let i = 0; i < 20; i++) {
      const out = await suggestTracks(ask({ seeds: [`jf:${id(1)}`], count: 20 }));
      expect(out.tracks.map((t) => t.key)).not.toContain(`jf:${id(99)}`);
    }
  });

  it("« Ne plus proposer » : ni la clé refusée, ni le même titre sous une autre clé", async () => {
    state.blockedKeys = [`jf:${id(10)}`];
    state.blockedIdentities = [trackIdentity("Titre 11", "Artiste 0")];
    for (let i = 0; i < 20; i++) {
      const keys = (await suggestTracks(ask({ count: 20 }))).tracks.map((t) => t.key);
      expect(keys).not.toContain(`jf:${id(10)}`);
      expect(keys).not.toContain(`jf:${id(11)}`);
    }
  });

  it("un compte qui ne voit pas la bibliothèque musique : rien, sans erreur", async () => {
    const out = await suggestTracks(ask({ view: { userId: "u", access: { mode: "none" }, favorites: new Set() } }));
    expect(out).toEqual({ tracks: [], library: 0, external: 0 });
  });

  it("une bibliothèque épuisée : une liste vide (la lecture s'arrête)", async () => {
    const all = [...state.rows.keys()].map((k) => `jf:${k}`);
    expect((await suggestTracks(ask({ exclude: all }))).tracks).toEqual([]);
  });

  it("avec un fournisseur : deux titres d'extension sur cinq, mêlés", async () => {
    const external = async () => ({ tracks: [ext(1, "Ailleurs 1", "X"), ext(2, "Ailleurs 2", "Y"), ext(3, "Ailleurs 3", "Z")], inLibrary: [] });
    const out = await suggestTracks(ask({ external }));
    expect(out).toMatchObject({ library: 3, external: 2 });
    expect(out.tracks.filter((t) => t.external).map((t) => t.key)).toEqual(["ext:fournisseur:t1", "ext:fournisseur:t2"]);
  });

  it("un titre d'extension que la bibliothèque propose dans le même lot n'est pas rendu deux fois", async () => {
    state.rows = new Map([[id(1), row(id(1), "Unique", "Seul")]]);
    const external = async () => ({ tracks: [ext(1, "Unique (Live)", "Seul"), ext(2, "Autre", "Seul")], inLibrary: [] });
    const out = await suggestTracks(ask({ external }));
    expect(out.tracks.map((t) => t.key)).toEqual([`jf:${id(1)}`, "ext:fournisseur:t2"]);
  });

  it("un fournisseur en panne : la bibliothèque seule, sans erreur", async () => {
    const external = async () => {
      throw new Error("invité muet");
    };
    const out = await suggestTracks(ask({ external }));
    expect(out).toMatchObject({ library: 5, external: 0 });
  });

  it("sans compte d'appel (aucune extension jointe) : la bibliothèque seule", async () => {
    const external = vi.fn(async () => ({ tracks: [ext(1, "Ailleurs", "X")], inLibrary: [] }));
    const out = await suggestTracks(ask({ user: null, external }));
    expect(external).not.toHaveBeenCalled();
    expect(out.external).toBe(0);
  });
});
