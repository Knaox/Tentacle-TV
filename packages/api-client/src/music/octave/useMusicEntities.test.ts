import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { FakeCore } from "../../core/data/testing";
import type { MusicProvider } from "../../pluginMusic/musicProvider";
import { giveMusicRowsToEngine } from "../rowsPort";
import { externalEntityKey, useMusicAlbumEntity } from "./useMusicEntities";

const provider: MusicProvider = { pluginId: "demo", name: "Démo", music: { search: "/search", resolve: "/resolve", album: "/album" } };
const KEY = "ext:demo:al";
const album = { key: KEY, title: "Marées" };

let title: string | null | undefined;
function Page({ from }: { from: MusicProvider | null }) {
  title = useMusicAlbumEntity(from, KEY).data?.title;
  return null;
}

describe("une page d'extension gardée de la veille", () => {
  let core: FakeCore;
  let asked = 0;
  beforeEach(async () => {
    core = await new FakeCore().start();
    asked = 0;
    // Sans réseau : l'extension ne répond pas.
    giveMusicRowsToEngine({ music: () => Promise.reject(new Error("unreachable")), extension: () => { asked += 1; return Promise.reject(new Error("unreachable")); } });
    core.client.setQueryData(externalEntityKey("album", KEY), album, { updatedAt: 1 });
  });
  afterEach(async () => {
    giveMusicRowsToEngine(null);
    await core.stop();
  });

  it("l'extension pas encore connue ne montre rien, et n'efface rien", async () => {
    const show = await core.mount(createElement(Page, { from: null }));
    expect(title ?? null).toBeNull();
    expect(asked).toBe(0);
    expect(core.client.getQueryData(externalEntityKey("album", KEY))).toEqual(album);
    await show(createElement(Page, { from: provider }));
    expect(title).toBe("Marées");
  });
});
