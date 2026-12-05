/**
 * Les écoutes complètes d'un titre suggéré par Enrichir : le compteur et le seuil de l'extension pour ses titres,
 * et pour un titre de la bibliothèque les écoutes menées au bout que les clients rapportent au cœur.
 */

import { beforeEach, describe, expect, it, vi } from "vitest";
import type { MusicTrack } from "../../contract/musicTypes";
import type { StoredSuggestion } from "./enrichRules";
import type { EnrichRecord } from "./enrichStore";

const state = vi.hoisted(() => ({ records: new Map<string, unknown>(), writes: 0 }));

vi.mock("./enrichStore", () => {
  const key = (u: string, p: string) => `${u}|${p}`;
  return {
    readEnrich: async (u: string, p: string) => (state.records.has(key(u, p)) ? structuredClone(state.records.get(key(u, p))) : null),
    writeEnrich: async (r: EnrichRecord) => {
      state.writes++;
      state.records.set(key(r.userId, r.playlistId), structuredClone(r));
    },
    enabledEnrichOf: async (u: string) => [...state.records.values()].map((r) => structuredClone(r) as EnrichRecord).filter((r) => r.userId === u && r.enabled),
    serialized: <T,>(_u: string, _p: string, task: () => Promise<T>) => task(),
  };
});
vi.mock("../../../plugins/runtime/accountRights", () => ({ mayUseIsolatedPlugin: async () => true }));
vi.mock("../../../plugins/runtime/runtimeRegistry", () => ({ isIsolatedPlugin: () => true, relayLookup: () => null, serverLocale: () => "fr" }));
vi.mock("../../../services/pluginManager", () => ({ DATA_DIR: "/nulle-part" }));
vi.mock("../../../services/pluginStorage/gate", () => ({ usablePlugins: () => [] }));

import { setSuggestionProvidersForTests, type GuestPost } from "../suggestProviders";
import { noteCompletedListen, providerPlays, resetEnrichPlaysForTests } from "./enrichPlays";

const ITEM = "a".repeat(32);
const USER = { userId: "u", username: "u", isAdmin: false };

function suggestion(id: string, key: string): StoredSuggestion {
  return { id, key, identity: id, track: { key } as MusicTrack, after: null, plays: 0, kept: false };
}

function record(playlistId: string, enabled: boolean, suggestions: StoredSuggestion[]): EnrichRecord {
  return { userId: "u", playlistId, enabled, suggestions, recent: [], drawnAt: 1 };
}

const playsOf = (playlistId: string) => (state.records.get(`u|${playlistId}`) as EnrichRecord).suggestions.map((s) => s.plays);

beforeEach(() => {
  state.records.clear();
  state.writes = 0;
  resetEnrichPlaysForTests();
  setSuggestionProvidersForTests([{ pluginId: "alpha", path: "/music/recommend" }]);
});

describe("écoutes complètes d'un titre de la bibliothèque", () => {
  it("compte dans chaque playlist enrichie du compte qui suggère ce titre, et nulle part ailleurs", async () => {
    state.records.set("u|p1", record("p1", true, [suggestion("a", `jf:${ITEM}`), suggestion("b", "jf:autre")]));
    state.records.set("u|p2", record("p2", true, [suggestion("c", `jf:${ITEM}`)]));
    state.records.set("u|p3", record("p3", false, [suggestion("d", `jf:${ITEM}`)]));
    state.records.set("v|p4", { ...record("p4", true, [suggestion("e", `jf:${ITEM}`)]), userId: "v" });
    expect(await noteCompletedListen("u", ITEM.toUpperCase())).toBe(2);
    expect(playsOf("p1")).toEqual([1, 0]);
    expect(playsOf("p2")).toEqual([1]);
    expect(playsOf("p3")).toEqual([0]);
    expect((state.records.get("v|p4") as EnrichRecord).suggestions[0]?.plays).toBe(0);
  });

  it("un titre qu'aucune playlist enrichie ne suggère : rien n'est écrit", async () => {
    state.records.set("u|p1", record("p1", true, [suggestion("a", "jf:autre")]));
    expect(await noteCompletedListen("u", ITEM)).toBe(0);
    expect(state.writes).toBe(0);
  });
});

describe("écoutes et seuil d'un fournisseur", () => {
  it("lit les écoutes de SES titres et son seuil ; un titre qu'il ne nomme pas vaut zéro", async () => {
    const post = vi.fn<GuestPost>(async () => ({ plays: { t1: 4, t9: 2 }, keepAfterPlays: 5 }));
    const told = await providerPlays(USER, [{ pluginId: "alpha", id: "t1" }, { pluginId: "alpha", id: "t2" }, { pluginId: "beta", id: "x" }], post);
    expect(post.mock.calls[0]?.slice(0, 2)).toEqual([{ pluginId: "alpha", path: "/music/recommend" }, "/plays"]);
    expect(post.mock.calls[0]?.[3]).toEqual({ ids: ["t1", "t2"] });
    expect([...told.plays]).toEqual([["ext:alpha:t1", 4], ["ext:alpha:t2", 0]]);
    expect(told.keepAfterPlays).toBe(5);
    expect(told.thresholds.get("alpha")).toBe(5);
  });

  it("sans titre à demander, le seuil n'est relu qu'une fois par minute", async () => {
    const post = vi.fn<GuestPost>(async () => ({ plays: {}, keepAfterPlays: 2 }));
    expect((await providerPlays(USER, [], post)).keepAfterPlays).toBe(2);
    expect((await providerPlays(USER, [], post)).keepAfterPlays).toBe(2);
    expect(post).toHaveBeenCalledTimes(1);
  });

  it("un fournisseur muet : son dernier seuil connu, aucune écoute", async () => {
    await providerPlays(USER, [], async () => ({ plays: {}, keepAfterPlays: 4 }));
    const told = await providerPlays(USER, [{ pluginId: "alpha", id: "t1" }], async () => null);
    expect(told.keepAfterPlays).toBe(4);
    expect(told.plays.size).toBe(0);
  });

  it("un seuil absent ou mal formé : jamais gardé (`null`)", async () => {
    expect((await providerPlays(USER, [], async () => ({ plays: {}, keepAfterPlays: 0 }))).keepAfterPlays).toBeNull();
    resetEnrichPlaysForTests();
    expect((await providerPlays(USER, [], async () => ({ plays: {} }))).keepAfterPlays).toBeNull();
  });

  it("aucun fournisseur : pas de seuil", async () => {
    setSuggestionProvidersForTests([]);
    expect((await providerPlays(USER, [], async () => ({ keepAfterPlays: 3 }))).keepAfterPlays).toBeNull();
  });
});
