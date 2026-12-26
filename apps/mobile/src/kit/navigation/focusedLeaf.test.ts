import { describe, expect, it } from "vitest";
import { focusedLeaf } from "./focusedLeaf";
import { OriginRegistry } from "./originRegistry";

const tabs = (state: unknown) => ({ key: "tabs-1", name: "(tabs)", state });

describe("l'écran regardé sous une route", () => {
  it("la page elle-même, l'onglet actif, puis ce qu'il contient", () => {
    expect(focusedLeaf({ key: "media-1", name: "media/[itemId]" })).toBe("media-1");
    expect(focusedLeaf(tabs({ index: 1, routes: [{ key: "home-1", name: "index" }, { key: "library-1", name: "library" }] }))).toBe("library-1");
    expect(focusedLeaf(tabs({ index: 0, routes: [{ key: "music-1", name: "music", state: { index: 0, routes: [{ key: "album-1", name: "album" }] } }] }))).toBe("album-1");
  });
  it("app fraîchement ouverte, onglets sans clé : on ne sait pas, et l'affiche retrouve quand même sa carte", () => {
    const scope = focusedLeaf(tabs({ routes: [{ name: "index" }] }));
    expect(scope).toBeNull();
    const registry = new OriginRegistry();
    const place = { x: 160, y: 390, w: 130, h: 195 };
    registry.add({ uid: 3, id: "media:2", scope: "home-1", image: null, radius: 12, measure: () => place, setHidden: () => undefined });
    const back = registry.arrival({ uid: 3, id: "media:2", scope }, scope, "media:2", { width: 412, height: 915, corner: 30 });
    expect(back?.rect).toEqual(place);
  });
});
