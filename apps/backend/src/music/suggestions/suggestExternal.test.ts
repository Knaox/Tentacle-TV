/**
 * Les fournisseurs de suggestions (contribution générique d'une extension) : ce que le cœur leur demande — les
 * graines décrites, leurs seuls identifiants à écarter — et ce qu'il garde de leur réponse : des titres à eux,
 * lisibles, ni exclus ni déjà dans la bibliothèque du compte. Aucune extension n'est nommée dans le cœur.
 */

import { beforeEach, describe, expect, it, vi } from "vitest";
import type { MusicTrack } from "../contract/musicTypes";
import type { IndexRow } from "../index/indexTypes";

const state = vi.hoisted(() => ({ owned: new Map<string, { id: string; kind: string }>() }));

vi.mock("../view/matchViews", () => ({ matchTracks: async (_v: unknown, queries: { ref: string }[]) => new Map(queries.filter((q) => state.owned.has(q.ref)).map((q) => [q.ref, state.owned.get(q.ref)!])) }));
vi.mock("../../plugins/runtime/accountRights", () => ({ mayUseIsolatedPlugin: async () => true }));
vi.mock("../../plugins/runtime/runtimeRegistry", () => ({ isIsolatedPlugin: () => true, relayLookup: () => null, serverLocale: () => "fr" }));
vi.mock("../../services/pluginManager", () => ({ DATA_DIR: "/nulle-part" }));
vi.mock("../../services/pluginStorage/gate", () => ({ usablePlugins: () => [] }));

import { externalSuggestions, seedsFor, type ExternalAsk } from "./suggestExternal";
import { setSuggestionProvidersForTests, type GuestPost } from "./suggestProviders";
import { trackIdentity } from "./suggestRules";

const USER = { userId: "u1", username: "Léa", isAdmin: false, session: "personal" as const };
const VIEW = { userId: "u1", access: { mode: "all" as const, libraryId: "lib" }, favorites: new Set<string>() };

function ext(plugin: string, n: number, title = `Titre ${n}`, extra: Partial<MusicTrack> = {}): MusicTrack {
  return { key: `ext:${plugin}:t${n}`, jellyfinId: null, external: { pluginId: plugin, id: `t${n}` }, title, artists: [{ name: "Artiste", mbid: null, jellyfinId: null }], ...extra } as MusicTrack;
}

const row = { id: "a".repeat(32), kind: "track", name: "Graine", artists: [{ id: "ar", name: "Artiste graine", mbid: "m1" }], albumName: "Album", durationMs: 1000, recordingMbid: "r1" } as unknown as IndexRow;

function ask(over: Partial<ExternalAsk> = {}): ExternalAsk {
  return { view: VIEW, user: USER, purpose: "continue", seeds: [{ kind: "library", row }], exclusions: { keys: new Set(), identities: new Set() }, count: 5, ...over };
}

beforeEach(() => {
  state.owned.clear();
  setSuggestionProvidersForTests([{ pluginId: "alpha", path: "/music/recommend" }]);
});

describe("fournisseurs de suggestions", () => {
  it("aucun fournisseur : rien, et personne n'est appelé", async () => {
    setSuggestionProvidersForTests([]);
    const post = vi.fn<GuestPost>(async () => ({ tracks: [ext("alpha", 1)] }));
    expect(await externalSuggestions(ask(), post)).toEqual({ tracks: [], inLibrary: [] });
    expect(post).not.toHaveBeenCalled();
  });

  it("le fournisseur reçoit le compte, les graines décrites, SES identifiants exclus et plus de titres qu'il n'en faut", async () => {
    const post = vi.fn<GuestPost>(async () => ({ tracks: [] }));
    const seeds: ExternalAsk["seeds"] = [{ kind: "library", row }, { kind: "external", ref: { pluginId: "alpha", id: "t7" } }, { kind: "external", ref: { pluginId: "beta", id: "x" } }];
    await externalSuggestions(ask({ purpose: "enrich", seeds, exclusions: { keys: new Set(["ext:alpha:t3", "ext:beta:z", "jf:abc"]), identities: new Set() } }), post);
    const [provider, subPath, caller, body, timeout] = post.mock.calls[0]!;
    expect(provider).toEqual({ pluginId: "alpha", path: "/music/recommend" });
    expect(subPath).toBe("");
    expect(caller).toEqual({ userId: "u1", userName: "Léa", isAdmin: false, session: "personal" });
    expect(timeout).toBe(4000);
    expect(body).toEqual({
      purpose: "enrich",
      seeds: [
        { externalId: null, title: "Graine", artists: [{ name: "Artiste graine", mbid: "m1" }], albumTitle: "Album", durationMs: 1000, recording: "r1" },
        { externalId: "t7", title: "", artists: [], albumTitle: null, durationMs: null, recording: null },
      ],
      exclude: ["t3"],
      count: 20,
    });
  });

  it("une graine d'une autre extension n'est pas décrite à ce fournisseur", () => {
    expect(seedsFor("alpha", [{ kind: "external", ref: { pluginId: "beta", id: "x" } }])).toEqual([]);
  });

  it("ne garde que des titres DU fournisseur, lisibles, hors exclusions", async () => {
    const post: GuestPost = async () => ({
      tracks: [
        ext("alpha", 1),
        ext("alpha", 2, "Illisible", { unavailable: "notStreamable" }),
        ext("alpha", 3, "Sondé non", { playable: "no" }),
        { ...ext("alpha", 4), key: "ext:beta:t4" },
        ext("beta", 5),
        { key: "jf:" + "b".repeat(32), title: "Se dit de la bibliothèque", artists: [] },
        ext("alpha", 6, "Exclu par clé"),
        ext("alpha", 7, "Exclu par titre"),
        ext("alpha", 8, "Titre 1 (Remastered)"),
        "pas un titre",
        ext("alpha", 9),
      ],
    });
    const exclusions = { keys: new Set(["ext:alpha:t6"]), identities: new Set([trackIdentity("Exclu par titre", "Artiste")]) };
    const out = await externalSuggestions(ask({ exclusions }), post);
    expect(out.tracks.map((t) => t.key)).toEqual(["ext:alpha:t1", "ext:alpha:t9"]);
  });

  it("un titre que la bibliothèque du compte a déjà n'est pas rendu hors bibliothèque : il lui revient", async () => {
    state.owned.set("ext:alpha:t2", { id: "c".repeat(32), kind: "track" });
    const out = await externalSuggestions(ask(), async () => ({ tracks: [ext("alpha", 1), ext("alpha", 2)] }));
    expect(out.tracks.map((t) => t.key)).toEqual(["ext:alpha:t1"]);
    expect(out.inLibrary.map((r) => r.id)).toEqual(["c".repeat(32)]);
  });

  it("un fournisseur muet, en panne ou qui répond n'importe quoi : aucun titre, sans erreur", async () => {
    expect((await externalSuggestions(ask(), async () => null)).tracks).toEqual([]);
    expect((await externalSuggestions(ask(), async () => { throw new Error("socket fermée"); })).tracks).toEqual([]);
    expect((await externalSuggestions(ask(), async () => ({ tracks: "non" }))).tracks).toEqual([]);
  });

  it("deux fournisseurs : chacun son tour, aucun ne prend tout le lot", async () => {
    setSuggestionProvidersForTests([{ pluginId: "alpha", path: "/a" }, { pluginId: "beta", path: "/b" }]);
    const post: GuestPost = async (provider) => ({ tracks: [1, 2, 3].map((n) => ext(provider.pluginId, n, `${provider.pluginId} ${n}`)) });
    const out = await externalSuggestions(ask(), post);
    expect(out.tracks.map((t) => t.key).slice(0, 4)).toEqual(["ext:alpha:t1", "ext:beta:t1", "ext:alpha:t2", "ext:beta:t2"]);
  });
});
