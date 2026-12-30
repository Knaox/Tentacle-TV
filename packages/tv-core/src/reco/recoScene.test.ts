import { describe, expect, it } from "vitest";
import { tvRecoLead, tvRecoScene } from "./recoScene";
import { tvRecoHero, tvRecoShelves, type TvRecoPageLike } from "./recoShelves";

interface Item { key: string; jellyfinItemId: string | null; backdropPath?: string | null }
const own = (id: string, backdropPath?: string | null): Item => ({ key: `movie:${id}`, jellyfinItemId: id, ...(backdropPath === undefined ? {} : { backdropPath }) });
const away = (id: string): Item => ({ key: `movie:${id}`, jellyfinItemId: null });
const page = (rows: Record<string, Item[]>): TvRecoPageLike<Item> => ({
  state: "ready", generating: false, refining: false, rows: Object.entries(rows).map(([key, items]) => ({ key, items })),
});
const ids = (items: readonly Item[]) => items.map((item) => item.jellyfinItemId);

describe("la scène de « Pour vous »", () => {
  it("cinq titres de la bibliothèque, notre meilleur d'abord, dans l'ordre du moteur", () => {
    const p = page({ trending: [own("t")], forYou: [away("x"), own("a"), own("b"), own("c"), own("d"), own("e"), own("f")] });
    expect(ids(tvRecoScene(p))).toEqual(["a", "b", "c", "d", "e"]);
    // Le premier est la tête d'avant : la même suggestion ouvre la page.
    expect(tvRecoScene(p)[0]).toBe(tvRecoHero(p));
  });

  it("une rangée trop courte se complète par les suivantes, sans doublon", () => {
    const p = page({ trending: [own("t"), own("a")], forYou: [own("a"), own("b")], inLibrary: [own("b"), own("c")] });
    expect(ids(tvRecoScene(p))).toEqual(["a", "b", "c", "t"]);
  });

  it("un titre sans image large passe après les autres", () => {
    const p = page({ forYou: [own("a", null), own("b", "/b.jpg"), own("c")] });
    expect(ids(tvRecoScene(p))).toEqual(["b", "c", "a"]);
    expect(ids(tvRecoScene(p, 2))).toEqual(["b", "c"]);
  });

  it("rien de la bibliothèque : aucune scène", () => {
    expect(tvRecoScene(page({ forYou: [away("x")] }))).toEqual([]);
    expect(tvRecoScene(undefined)).toEqual([]);
  });

  it("les étagères ne répètent pas les titres de la scène", () => {
    const p = page({ forYou: ["a", "b", "c", "d", "e", "f", "g", "h"].map((id) => own(id)), inLibrary: ["a", "i", "j", "k"].map((id) => own(id)) });
    const shelves = tvRecoShelves(p, { scene: tvRecoScene(p) });
    expect(shelves.map((shelf) => ids(shelf.items))).toEqual([["f", "g", "h"], ["i", "j", "k"]]);
  });
});

describe("la raison de la scène", () => {
  it("la correspondance et la raison, en une phrase", () => {
    expect(tvRecoLead("94 % pour vous", "Parce que vous avez aimé Tears of Steel")).toBe("94 % pour vous, parce que vous avez aimé Tears of Steel");
    expect(tvRecoLead("88 % pour vous", "Musique de Jan Morgenstern")).toBe("88 % pour vous, musique de Jan Morgenstern");
    expect(tvRecoLead("88 % pour vous", "À la mode")).toBe("88 % pour vous, à la mode");
    expect(tvRecoLead("88 % pour vous", "HBO en ce moment")).toBe("88 % pour vous, HBO en ce moment");
  });

  it("l'une sans l'autre, ou aucune", () => {
    expect(tvRecoLead(null, "Avec Cary Grant")).toBe("Avec Cary Grant");
    expect(tvRecoLead("94 % pour vous", null)).toBe("94 % pour vous");
    expect(tvRecoLead(null, null)).toBeUndefined();
  });
});
