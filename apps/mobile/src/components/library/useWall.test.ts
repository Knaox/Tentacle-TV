/**
 * Le mur d'une bibliothèque, monté pour de vrai sur un moteur de doublure : combien d'affiches il relit pour leur couleur quand on
 * le quitte et qu'on y revient, après un redémarrage, après un ajout. Damien, 28/12 : « il ne le refait plus une deuxième fois ».
 */
import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { LibraryBrowseState } from "@tentacle-tv/core/generated/LibraryBrowseState";
import { FakeCore } from "../../../../../packages/api-client/src/core/data/testing";

const read = vi.hoisted(() => ({ urls: [] as string[] }));
vi.mock("react-native", () => ({ AppState: { currentState: "active", addEventListener: () => ({ remove: () => undefined }) } }));
vi.mock("@tentacle-tv/core-native", () => ({ PIXELS_SIDE: 64 }));
vi.mock("@/core/picturePixels", () => ({ picturePixels: async (url: string) => { read.urls.push(url); return "pixels"; } }));
vi.mock("@/components/catalog/wallKeys", () => import("../catalog/wallKeys"));
vi.mock("@/components/catalog/useToneLearner", () => import("../catalog/useToneLearner"));

import { useWall, type Wall } from "./useWall";

/** L'appareil : ce qu'il sait des couleurs, et le mur qu'il a gardé. Il survit à un redémarrage de l'app. */
let titles: string[];
let toned: Set<string>;
let kept: string[] | null;
const FIRST = 3;
let clock = 0;

const poster = (id: string) => `http://h/Items/${id}/Images/Primary?tag=${id}`;
const orderOf = (ids: readonly string[]) => ({
  // Les couleurs d'abord (à l'envers de l'alphabet, pour les distinguer), puis ce qui n'est pas lu.
  keys: [...ids.filter((id) => toned.has(id)).sort().reverse(), ...ids.filter((id) => !toned.has(id))],
  ribbon: null, wants: ids.filter((id) => !toned.has(id)).map(poster), of: ids.length, at: (clock += 1),
});
const page = (ids: readonly string[]) => ({
  tiles: ids.map((id) => ({ key: id, id, kind: "Movie", title: id, poster: poster(id), watched: false, favorite: false, listed: false, target: id })),
  total: titles.length, nextStart: null, order: orderOf(ids), marks: [], time: null, platforms: [],
});

const start = async () => {
  let shown: string[] = [];
  return new FakeCore()
    .on("library.wallView", ({ whole }) => {
      // L'ouverture : le mur gardé, sinon la première page ; puis le reste.
      const before = !whole && kept;
      shown = before || (whole || titles.length <= FIRST ? titles : titles.slice(0, FIRST));
      const rest = !whole && (!!before || shown.length < titles.length);
      if (!before && shown.length === titles.length) kept = titles;
      return { page: page(shown), rest, nextStart: null };
    })
    .on("library.wallOrder", () => orderOf(shown))
    .on("appearance.learn", ({ url }) => { toned.add(/Items\/(\w+)/.exec(String(url))![1]); return {}; })
    .start();
};

const STATE = { sortBy: "Color", sortOrder: "Ascending", platformIds: [] } as unknown as LibraryBrowseState;
const SIZES = { posterHeight: 300, bannerHeight: 0, logoHeight: 0 };
let wall: Wall;
function Screen() {
  wall = useWall("films", STATE, SIZES);
  return null;
}
const shownKeys = () => wall.tiles.map((tile) => tile.key);

let core: FakeCore;
beforeEach(async () => {
  [titles, toned, kept, read.urls] = [["a", "b", "c", "d", "e"], new Set(), null, []];
  core = await start();
});
afterEach(() => core.stop());

describe("une bibliothèque rangée par couleur", () => {
  it("lit chaque affiche une fois, et plus aucune en y revenant dans la même séance", async () => {
    const show = await core.mount(createElement(Screen));
    await core.settle();
    expect(read.urls).toHaveLength(5);
    expect(shownKeys()).toEqual(["e", "d", "c", "b", "a"]);
    await show(null);
    await show(createElement(Screen));
    await core.settle();
    expect(read.urls).toHaveLength(5);
    expect(shownKeys()).toEqual(["e", "d", "c", "b", "a"]);
  });

  it("se rouvre dans son ordre après un redémarrage, sans une image ; un ajout en lit une seule", async () => {
    await core.mount(createElement(Screen));
    await core.settle();
    await core.stop();
    read.urls = [];
    core = await start();
    const orders: string[] = [];
    function Watching() {
      const now = useWall("films", STATE, SIZES);
      if (now.tiles.length > 0) orders.push(now.tiles.map((tile) => tile.key).join(""));
      return null;
    }
    await core.mount(createElement(Watching));
    await core.settle();
    // Jamais l'ordre alphabétique, jamais une partie : le bon ordre, du premier dessin au dernier.
    expect(new Set(orders)).toEqual(new Set(["edcba"]));
    expect(read.urls).toEqual([]);

    await core.stop();
    titles = ["a", "b", "bb", "c", "d", "e"];
    core = await start();
    await core.mount(createElement(Screen));
    await core.settle();
    expect(read.urls).toEqual([poster("bb")]);
    expect(shownKeys()).toEqual(["e", "d", "c", "bb", "b", "a"]);
  });
});
