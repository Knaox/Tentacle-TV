import { describe, expect, it } from "vitest";
import type { OctaveLibraryItem } from "@tentacle-tv/core/generated/octave/OctaveLibraryItem";
import { buildLibraryRows, itemsOf, movedTo } from "./libraryRows";

const items = (...keys: string[]) => keys.map((key) => ({ key }));
const keysOf = (list: readonly { key: string }[]) => list.map(({ key }) => key);

describe("la grille de la bibliothèque en rangées", () => {
  it("sans favori : la grille d'avant, sans aucun titre", () => {
    const rows = buildLibraryRows({ favorites: [], rest: items("a", "b", "c"), columns: 2 });
    expect(rows.map((r) => r.type)).toEqual(["cards", "cards"]);
    expect(rows[0]).toMatchObject({ items: items("a", "b") });
    expect(rows[1]).toMatchObject({ items: items("c") });
  });

  it("avec favoris : « Vos favoris », ses cartes, puis le titre du reste et ses cartes — jamais mêlés dans une rangée", () => {
    const rows = buildLibraryRows({ favorites: items("f1", "f2", "f3"), rest: items("a"), columns: 2 });
    expect(rows.map((r) => (r.type === "title" ? `T:${r.section}` : keysOf(r.items).join("+")))).toEqual(["T:favorites", "f1+f2", "f3", "T:rest", "a"]);
  });

  it("que des favoris : pas de titre du reste", () => {
    const rows = buildLibraryRows({ favorites: items("f1"), rest: [], columns: 3 });
    expect(rows.map((r) => r.type)).toEqual(["title", "cards"]);
  });

  it("des clés stables et uniques (la virtualisation les suit)", () => {
    const rows = buildLibraryRows({ favorites: items("x"), rest: items("x2", "y"), columns: 1 });
    const keys = rows.map((r) => r.key);
    expect(new Set(keys).size).toBe(keys.length);
  });

  it("un album glissé d'une page à l'autre entre deux lectures ne se montre qu'une fois", () => {
    const page = (...keys: string[]) => keys.map((key) => ({ kind: "album", key, album: {} })) as OctaveLibraryItem[];
    expect(keysOf(itemsOf([page("a", "b"), page("b", "c")]))).toEqual(["a", "b", "c"]);
  });

  it("un glisser se voit avant la réponse", () => {
    expect(keysOf(movedTo(items("a", "b", "c"), "c", 0))).toEqual(["c", "a", "b"]);
    expect(keysOf(movedTo(items("a", "b", "c"), "a", 9))).toEqual(["b", "c", "a"]);
    expect(keysOf(movedTo(items("a", "b"), "z", 0))).toEqual(["a", "b"]);
  });
});
