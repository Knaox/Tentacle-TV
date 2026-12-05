/**
 * Enrichir : offert seulement avec un fournisseur ; allumé, des suggestions à des places STABLES (aucun nouveau
 * tirage à la relecture) ; coupé, plus rien — et rallumé, les mêmes ; « Autres suggestions » ; un titre ajouté à la
 * playlist ou refusé quitte la liste ; le seuil d'écoutes complètes ; rien n'est jamais écrit dans la playlist.
 */

import { beforeEach, describe, expect, it, vi } from "vitest";
import type { MusicTrack } from "../../contract/musicTypes";
import type { EnrichRecord } from "./enrichStore";

const state = vi.hoisted(() => ({
  records: new Map<string, unknown>(),
  entries: [] as string[] | null,
  visible: true,
  providers: 1,
  threshold: 3 as number | null,
  externalPlays: new Map<string, number>(),
  owned: new Map<string, { id: string }>(),
  blocked: [] as string[],
  blocks: [] as [string, string][],
  draws: [] as { exclude: string[]; count: number }[],
  events: [] as string[],
  next: 0,
}));

const PL = "c".repeat(32);
const id = (n: number) => n.toString(16).padStart(32, "0");

vi.mock("./enrichStore", () => {
  const key = (u: string, p: string) => `${u}|${p}`;
  const empty = (userId: string, playlistId: string) => ({ userId, playlistId, enabled: false, suggestions: [], recent: [], drawnAt: null });
  return {
    emptyRecord: empty,
    readEnrich: async (u: string, p: string) => (state.records.has(key(u, p)) ? structuredClone(state.records.get(key(u, p))) : null),
    writeEnrich: async (r: EnrichRecord) => void state.records.set(key(r.userId, r.playlistId), structuredClone(r)),
    enabledEnrichOf: async (u: string) => [...state.records.values()].map((r) => structuredClone(r) as EnrichRecord).filter((r) => r.userId === u && r.enabled),
    forgetEnrich: async (u: string, p: string) => void state.records.delete(key(u, p)),
    serialized: <T,>(_u: string, _p: string, task: () => Promise<T>) => task(),
  };
});
vi.mock("../../playlistMembers/playlistAccess", () => ({ playlistAccess: async () => (state.visible ? { readerId: "u", playlist: {}, right: "owner" } : null) }));
vi.mock("../../playlists/playlistJellyfin", () => ({
  playlistEntries: async () => (state.entries ? state.entries.map((itemId) => ({ entryId: `e-${itemId}`, itemId, plays: { plays: 0, lastPlayedAt: null } })) : null),
}));
vi.mock("../suggestProviders", () => ({
  providersFor: async () => Array.from({ length: state.providers }, () => ({ pluginId: "fournisseur", path: "/music/recommend" })),
  callerOf: () => ({}),
  postToGuest: async () => null,
}));
vi.mock("./enrichPlays", () => ({
  providerPlays: async (_user: unknown, refs: { pluginId: string; id: string }[]) => ({
    plays: new Map(refs.map((r) => [`ext:${r.pluginId}:${r.id}`, state.externalPlays.get(r.id) ?? 0])),
    thresholds: new Map([["fournisseur", state.threshold]]),
    keepAfterPlays: state.threshold,
  }),
}));
vi.mock("../suggestService", () => ({
  suggestTracks: async (ask: { exclude: string[]; count: number }) => {
    state.draws.push({ exclude: [...ask.exclude], count: ask.count });
    const tracks: MusicTrack[] = [];
    for (let i = 0; i < ask.count; i++) {
      const n = ++state.next;
      // Un titre de la bibliothèque sur deux, un titre d'extension sur deux.
      tracks.push((n % 2 === 0
        ? { key: `jf:${id(1000 + n)}`, jellyfinId: id(1000 + n), external: null, title: `Suggéré ${n}`, artists: [{ name: "Artiste", mbid: null, jellyfinId: null }] }
        : { key: `ext:fournisseur:t${n}`, jellyfinId: null, external: { pluginId: "fournisseur", id: `t${n}` }, title: `Suggéré ${n}`, artists: [{ name: "Artiste", mbid: null, jellyfinId: null }] }) as MusicTrack);
    }
    return { tracks, library: 0, external: 0 };
  },
}));
vi.mock("../blockStore", () => ({
  blockedFor: async () => ({ keys: new Set(state.blocked), identities: new Set<string>() }),
  blockTrack: async (_u: string, key: string, identity: string) => void state.blocks.push([key, identity]),
}));
vi.mock("../../view/matchViews", () => ({ matchTracks: async (_v: unknown, queries: { ref: string }[]) => new Map(queries.filter((q) => state.owned.has(q.ref)).map((q) => [q.ref, state.owned.get(q.ref)!])) }));
vi.mock("../suggestExternal", () => ({ matchQuery: (track: MusicTrack) => ({ ref: track.key }) }));
vi.mock("../../index/indexQueries", () => ({ rowsByIds: async (ids: string[]) => new Map(ids.map((i) => [i, { id: i, kind: "track" }])) }));
vi.mock("../../view/viewContext", () => ({
  visibleRows: (_v: unknown, rows: Iterable<unknown>) => [...rows],
  tracksOf: async (_v: unknown, rows: { id: string }[]) => rows.map((r) => ({ key: `jf:${r.id}`, jellyfinId: r.id, external: null, title: "relu dans l'index", artists: [] })),
}));
vi.mock("../../events/musicSend", () => ({ sendMusicEvent: (_users: string[], event: { type: string }) => void state.events.push(event.type) }));

import { dropSuggestion, enrichState, refreshEnrich, setEnrich, type EnrichCall } from "./enrichService";

const CALL: EnrichCall = { view: { userId: "u", access: { mode: "all", libraryId: "lib" }, favorites: new Set() }, user: { userId: "u", username: "u", isAdmin: false }, playlistId: PL };

async function stateNow() {
  const out = await enrichState(CALL);
  if (!out.ok) throw new Error(out.failure);
  return out.state;
}

beforeEach(() => {
  Object.assign(state, { entries: Array.from({ length: 20 }, (_, i) => id(i + 1)), visible: true, providers: 1, threshold: 3, blocked: [], blocks: [], draws: [], events: [], next: 0 });
  state.records.clear();
  state.externalPlays.clear();
  state.owned.clear();
});

describe("Enrichir une playlist", () => {
  it("sans fournisseur : rien n'est offert, et allumer est refusé", async () => {
    state.providers = 0;
    expect(await stateNow()).toMatchObject({ offered: false, enabled: false, suggestions: [], keepAfterPlays: null });
    expect(await setEnrich(CALL, true)).toEqual({ ok: false, failure: "not_offered" });
  });

  it("offert mais coupé : la bascule s'affiche, aucune suggestion, le seuil est dit", async () => {
    expect(await stateNow()).toEqual({ playlistId: PL, offered: true, enabled: false, preparing: false, suggestions: [], keepAfterPlays: 3 });
    expect(state.draws).toEqual([]);
  });

  it("allumer tire une suggestion pour cinq titres, chacune ancrée à un titre de la playlist", async () => {
    const out = await setEnrich(CALL, true);
    expect(out.ok && out.state.suggestions).toHaveLength(4);
    const entryKeys = state.entries!.map((e) => `jf:${e}`);
    if (out.ok) for (const s of out.state.suggestions) expect(entryKeys).toContain(s.after);
    // Toute la playlist est écartée du tirage.
    expect(state.draws[0]?.exclude).toEqual(expect.arrayContaining(entryKeys));
    expect(state.events).toContain("music:enrich");
  });

  it("les places sont STABLES : relire ne tire rien et rend les mêmes suggestions aux mêmes places", async () => {
    await setEnrich(CALL, true);
    const first = await stateNow();
    const second = await stateNow();
    expect(second.suggestions.map((s) => [s.id, s.after])).toEqual(first.suggestions.map((s) => [s.id, s.after]));
    expect(state.draws).toHaveLength(1);
  });

  it("couper : plus aucune suggestion ; rallumer : les mêmes, sans nouveau tirage", async () => {
    await setEnrich(CALL, true);
    const before = (await stateNow()).suggestions.map((s) => s.id);
    const off = await setEnrich(CALL, false);
    expect(off.ok && off.state).toMatchObject({ enabled: false, suggestions: [] });
    const on = await setEnrich(CALL, true);
    expect(on.ok && on.state.suggestions.map((s) => s.id)).toEqual(before);
    expect(state.draws).toHaveLength(1);
  });

  it("« Autres suggestions » : un nouveau tirage qui ne redonne pas les précédentes", async () => {
    await setEnrich(CALL, true);
    const before = (await stateNow()).suggestions.map((s) => s.track.key);
    const out = await refreshEnrich(CALL);
    const after = out.ok ? out.state.suggestions.map((s) => s.track.key) : [];
    expect(after).toHaveLength(4);
    for (const key of after) expect(before).not.toContain(key);
    expect(state.draws[1]?.exclude).toEqual(expect.arrayContaining(before));
  });

  it("« Autres suggestions » sur une playlist non enrichie est refusé", async () => {
    expect(await refreshEnrich(CALL)).toEqual({ ok: false, failure: "not_enabled" });
  });

  it("une suggestion retirée quitte la liste ; « Ne plus proposer » retient son titre", async () => {
    await setEnrich(CALL, true);
    const [first, second] = (await stateNow()).suggestions;
    const removed = await dropSuggestion(CALL, first!.id, false);
    expect(removed.ok && removed.state.suggestions.map((s) => s.id)).not.toContain(first!.id);
    expect(state.blocks).toEqual([]);
    await dropSuggestion(CALL, second!.id, true);
    expect(state.blocks.map(([key]) => key)).toEqual([second!.track.key]);
    // Une suggestion déjà partie : l'état courant, sans erreur.
    expect((await dropSuggestion(CALL, first!.id, false)).ok).toBe(true);
  });

  it("un titre suggéré que l'utilisateur ajoute à la playlist quitte les suggestions", async () => {
    await setEnrich(CALL, true);
    const library = (await stateNow()).suggestions.find((s) => s.track.key.startsWith("jf:"))!;
    state.entries = [...state.entries!, library.track.key.slice(3)];
    expect((await stateNow()).suggestions.map((s) => s.id)).not.toContain(library.id);
  });

  it("une ancre retirée de la playlist : la suggestion prend une autre place, la même à chaque lecture", async () => {
    await setEnrich(CALL, true);
    const victim = (await stateNow()).suggestions[0]!;
    state.entries = state.entries!.filter((e) => `jf:${e}` !== victim.after);
    const first = (await stateNow()).suggestions.find((s) => s.id === victim.id)!;
    const second = (await stateNow()).suggestions.find((s) => s.id === victim.id)!;
    expect(first.after).not.toBe(victim.after);
    expect(state.entries.map((e) => `jf:${e}`)).toContain(first.after);
    expect(second.after).toBe(first.after);
  });

  it("le seuil d'écoutes complètes : gardée hors ligne à partir du seuil, et pour de bon", async () => {
    await setEnrich(CALL, true);
    const external = (await stateNow()).suggestions.find((s) => s.track.external)!;
    expect(external).toMatchObject({ plays: 0, keepOffline: false });
    state.externalPlays.set(external.track.external!.id, 2);
    expect((await stateNow()).suggestions.find((s) => s.id === external.id)).toMatchObject({ plays: 2, keepOffline: false });
    state.externalPlays.set(external.track.external!.id, 3);
    expect((await stateNow()).suggestions.find((s) => s.id === external.id)).toMatchObject({ plays: 3, keepOffline: true });
    // Le fournisseur change son seuil ou ne répond plus : ce qui est gardé le reste.
    state.threshold = null;
    state.externalPlays.clear();
    expect((await stateNow()).suggestions.find((s) => s.id === external.id)).toMatchObject({ keepOffline: true });
    // « Autres suggestions » ne retire pas une suggestion gardée.
    const refreshed = await refreshEnrich(CALL);
    expect(refreshed.ok && refreshed.state.suggestions.map((s) => s.id)).toContain(external.id);
  });

  it("un titre d'extension arrivé dans la bibliothèque devient le titre de la bibliothèque, à la même place", async () => {
    await setEnrich(CALL, true);
    const external = (await stateNow()).suggestions.find((s) => s.track.external)!;
    state.owned.set(external.track.key, { id: id(777) });
    const now = (await stateNow()).suggestions.find((s) => s.id === external.id)!;
    expect(now.track.key).toBe(`jf:${id(777)}`);
    expect(now.after).toBe(external.after);
  });

  it("une playlist que le compte ne voit pas : 404, et son état est oublié", async () => {
    await setEnrich(CALL, true);
    state.visible = false;
    expect(await enrichState(CALL)).toEqual({ ok: false, failure: "not_found" });
    expect(state.records.size).toBe(0);
  });

  it("Jellyfin muet : indisponible, sans rien perdre", async () => {
    await setEnrich(CALL, true);
    state.entries = null;
    expect(await enrichState(CALL)).toEqual({ ok: false, failure: "unavailable" });
    expect(state.records.size).toBe(1);
  });

  it("une playlist vide : enrichie, mais sans suggestion", async () => {
    state.entries = [];
    const out = await setEnrich(CALL, true);
    expect(out.ok && out.state).toMatchObject({ enabled: true, suggestions: [] });
  });
});
