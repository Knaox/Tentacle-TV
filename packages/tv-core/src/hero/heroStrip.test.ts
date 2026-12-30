import { describe, expect, it } from "vitest";
import { forYouEntryKey, homeEntryKey } from "../focus/homeEntry";
import { heroStripMove, heroStripEntry, heroStripFollow, heroStripIndexOf, heroStripKey, heroStripShown } from "./heroStrip";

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

  it("de retour du lecteur, la scène suit le titre qu'on vient de lire, remonté en tête", () => {
    expect(heroStripFollow("tos", 2, ["tos", "spring", "cam"])).toBe(0);
    expect(heroStripFollow("spring", 0, ["tos", "spring", "cam"])).toBe(1);
    // Fini, il a quitté la bande : celui qui prend sa place, ou le dernier.
    expect(heroStripFollow("cam", 1, ["tos", "spring"])).toBe(1);
    expect(heroStripFollow("cam", 4, ["tos", "spring"])).toBe(1);
    expect(heroStripFollow(null, 0, [])).toBe(0);
  });
});
