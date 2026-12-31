import { describe, expect, it } from "vitest";
import { CARD_SIZES } from "../cards/cardSize";
import { forYouEntryKey, homeEntryKey } from "../focus/homeEntry";
import { rowRevealOffset } from "../focus/burstFollow";
import {
  heroArtWindow, heroStripEntry, heroStripFirst, heroStripIndexOf, heroStripInView, heroStripKey, heroStripMove, heroStripShown, heroStripTileWidth, HERO_STRIP_VISIBLE,
} from "./heroStrip";

describe("la bande de la scène", () => {
  it("les deux pages s'ouvrent sur sa première vignette", () => {
    const home = { failed: false, loading: false, empty: false, hasHero: true, firstRowKey: "library:films" };
    expect(homeEntryKey(home)).toBe(heroStripKey(0));
    expect(forYouEntryKey({ status: null, hasHero: true, firstShelfKey: "forYou" })).toBe(heroStripKey(0));
  });

  it("une clé par vignette, et chaque clé retrouve sa place", () => {
    const keys = [0, 1, 2, 3, 4].map(heroStripKey);
    expect(new Set(keys).size).toBe(5);
    expect(keys.map(heroStripIndexOf)).toEqual([0, 1, 2, 3, 4]);
  });

  it("une clé d'ailleurs n'est pas une vignette", () => {
    for (const key of [null, "", "nav:Home", "library:films:2", "hero:", "hero:list", "section:hero"]) expect(heroStripIndexOf(key)).toBeNull();
  });

  it("DROITE et GAUCHE vont d'une vignette à l'autre, sans boucler ; la première mène au rail", () => {
    expect(heroStripMove("droite", 0, 5)).toEqual({ kind: "tile", index: 1 });
    expect(heroStripMove("droite", 4, 5)).toEqual({ kind: "stay" });
    expect(heroStripMove("gauche", 3, 5)).toEqual({ kind: "tile", index: 2 });
    expect(heroStripMove("gauche", 0, 5)).toEqual({ kind: "rail" });
    // Un seul titre (« Un titre choisi ») : une bande d'une vignette, mêmes règles.
    expect(heroStripMove("droite", 0, 1)).toEqual({ kind: "stay" });
    expect(heroStripMove("gauche", 0, 1)).toEqual({ kind: "rail" });
  });

  it("BAS mène aux rangées, HAUT ne fait rien", () => {
    expect(heroStripMove("bas", 2, 5)).toEqual({ kind: "rows" });
    expect(heroStripMove("haut", 2, 5)).toEqual({ kind: "stay" });
  });

  it("HAUT depuis les rangées rend la vignette que la scène montre", () => {
    expect(heroStripEntry(3, 5)).toBe("hero:3");
    expect(heroStripEntry(0, 5)).toBe("hero:primary");
    expect(heroStripEntry(0, 0)).toBeNull();
  });

  it("la liste raccourcit (un titre fini, retiré) : la scène montre la dernière vignette restée", () => {
    expect(heroStripShown(4, 3)).toBe(2);
    expect(heroStripEntry(4, 3)).toBe("hero:2");
    expect(heroStripShown(2, 5)).toBe(2);
    expect(heroStripShown(0, 0)).toBe(0);
  });
});

describe("la bande va au-delà de cinq reprises", () => {
  const shown = (first: number, count: number) => Array.from({ length: count }, (_, i) => i).filter((i) => heroStripInView(first, i, 5));
  const walk = (steps: number[], count: number) => steps.reduce((first, index) => heroStripFirst(first, index, count, 5), 0);

  it("au repos, et jusqu'à la cinquième, rien ne bouge et cinq vignettes se voient", () => {
    for (const index of [0, 1, 2, 3, 4]) expect(heroStripFirst(0, index, 12, 5)).toBe(0);
    expect(shown(0, 12)).toEqual([0, 1, 2, 3, 4]);
  });

  it("la sixième entre à droite, la première sort ; une vignette à la fois", () => {
    expect(heroStripMove("droite", 4, 12)).toEqual({ kind: "tile", index: 5 });
    expect(walk([4, 5], 12)).toBe(1);
    expect(shown(1, 12)).toEqual([1, 2, 3, 4, 5]);
    expect(walk([4, 5, 6, 7], 12)).toBe(3);
  });

  it("GAUCHE ne la ramène que lorsque la vignette visée n'est plus à l'écran", () => {
    expect(walk([5, 6, 7, 6, 5, 4, 3], 12)).toBe(3);
    expect(walk([5, 6, 7, 6, 5, 4, 3, 2], 12)).toBe(2);
    expect(walk([11, 0], 12)).toBe(0);
  });

  it("elle s'arrête sur la dernière, sans vide derrière elle ; une bande courte ne défile jamais", () => {
    expect(heroStripFirst(0, 11, 12, 5)).toBe(7);
    expect(heroStripMove("droite", 11, 12)).toEqual({ kind: "stay" });
    for (const count of [1, 3, 5]) expect(heroStripFirst(4, count - 1, count, 5)).toBe(0);
    // La liste raccourcit pendant qu'elle est défilée.
    expect(heroStripFirst(7, 6, 7, 5)).toBe(2);
  });

  it.each(CARD_SIZES)("taille %s : dit ce que montre le défilement des rangées, aux cotes de la bande", (size) => {
    const [content, gap, leading, trailing] = [1656, 24, 168, 96];
    const visible = HERO_STRIP_VISIBLE[size];
    const width = heroStripTileWidth(content, gap, visible);
    const count = 12;
    // Toute la largeur du contenu, sans qu'une vignette dépasse.
    expect(visible * width + (visible - 1) * gap).toBe(content);
    const track = { leading, trailing, viewport: 1920, content: leading + count * width + (count - 1) * gap + trailing };
    let first = 0;
    let offset = 0;
    for (const index of [1, 2, 3, 4, 5, 6, 7, 8, 7, 6, 5, 4, 3, 2, 1, 0, 1, 11, 10, 6, 0]) {
      first = heroStripFirst(first, index, count, visible);
      offset = rowRevealOffset({ left: leading + index * (width + gap), width }, track, offset);
      expect(offset).toBe(first * (width + gap));
    }
  });

  it("Normale est la bande de l'artefact ; plus grandes, elles sont moins nombreuses", () => {
    expect(heroStripTileWidth(1656, 24, HERO_STRIP_VISIBLE.normal)).toBe(312);
    expect(CARD_SIZES.map((size) => heroStripTileWidth(1656, 24, HERO_STRIP_VISIBLE[size]))).toEqual([256, 312, 396]);
    expect(CARD_SIZES.map((size) => HERO_STRIP_VISIBLE[size])).toEqual([6, 5, 4]);
  });

  it("prépare les titres autour de la vignette visée, cinq à la fois", () => {
    expect(heroArtWindow(0, 12)).toEqual({ start: 0, end: 5 });
    expect(heroArtWindow(2, 12)).toEqual({ start: 0, end: 5 });
    expect(heroArtWindow(6, 12)).toEqual({ start: 4, end: 9 });
    expect(heroArtWindow(11, 12)).toEqual({ start: 7, end: 12 });
    expect(heroArtWindow(3, 5)).toEqual({ start: 0, end: 5 });
    expect(heroArtWindow(0, 0)).toEqual({ start: 0, end: 0 });
  });
});
