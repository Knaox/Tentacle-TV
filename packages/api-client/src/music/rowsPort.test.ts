import { afterEach, describe, expect, it, vi } from "vitest";
import { fetchExternalAlbum, fetchPendingMusic } from "../pluginMusic/musicRequests";
import type { MusicProvider } from "../pluginMusic/musicProvider";
import { musicApi } from "./musicApi";
import { giveMusicRowsToEngine, undressed } from "./rowsPort";

const provider: MusicProvider = { pluginId: "demo", name: "Démo", music: { search: "/search", resolve: "/resolve", album: "/album", pending: "/pending" } };

describe("qui rend les listes de musique", () => {
  const fetched = vi.fn(async () => new Response("[]", { status: 200 }));
  afterEach(() => {
    giveMusicRowsToEngine(null);
    vi.unstubAllGlobals();
    fetched.mockClear();
  });

  it("sans moteur, le serveur, comme avant", async () => {
    vi.stubGlobal("fetch", fetched);
    await musicApi.playlists();
    expect(fetched).toHaveBeenCalledTimes(1);
  });

  it("le moteur là, plus rien ne part d'ici : bibliothèque et extension", async () => {
    vi.stubGlobal("fetch", fetched);
    const asked: unknown[] = [];
    giveMusicRowsToEngine({
      music: async (call) => { asked.push(call); return [] as never; },
      extension: async (call) => { asked.push(call); return null; },
    });
    await musicApi.albums(null, 60, "name");
    await musicApi.byMbid(["x"]);
    expect(await fetchExternalAlbum(provider, "al")).toBeNull();
    expect(await fetchPendingMusic(provider)).toEqual({ items: [] });
    expect(asked).toEqual([{ call: "albums", cursor: null, limit: 60, sort: "name" }, { call: "byMbid", recordings: ["x"] }, { call: "album", id: "al" }, { call: "pending" }]);
    expect(fetched).not.toHaveBeenCalled();
  });

  it("ce qui n'est qu'à l'écran ne part ni au serveur, ni dans un stockage", () => {
    const plain = { key: "ext:demo:1", title: "x" };
    expect(undressed({ ...plain, playability: null, artwork: { uri: "a" }, owned: {} })).toEqual(plain);
    expect(undressed(plain)).toBe(plain);
  });
});
