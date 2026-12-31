import { describe, expect, it } from "vitest";
import { tvHomeArranged, tvHomeRowOrder, tvHomeRowShown } from "./homeRows";

const rows = ["resume", "nextUp", "watchlist", "watched", "reco:forYou", "library:films", "reco:inLibrary", "library:courts"].map((key) => ({ key }));
const keys = (list: { key: string }[]) => list.map((row) => row.key);

describe("les rangées de l'Accueil", () => {
  it("le compte n'a rien rangé : l'ordre de l'artefact", () => {
    expect(keys(tvHomeRowOrder(rows, false))).toEqual([
      "resume", "library:films", "library:courts", "watchlist", "reco:forYou", "reco:inLibrary", "nextUp", "watched",
    ]);
  });

  it("le compte a rangé son accueil : son ordre", () => {
    expect(keys(tvHomeRowOrder(rows, true))).toEqual(keys(rows));
  });

  it("choisir le bandeau enregistre la mise en page sans rien ranger : l'ordre de l'artefact reste", () => {
    const catalog = [{ key: "resume", enabled: true }, { key: "nextUp", enabled: true }, { key: "favorites", enabled: false }];
    expect(tvHomeArranged(undefined)).toBe(false);
    expect(tvHomeArranged({ stored: false, rows: catalog, catalog })).toBe(false);
    expect(tvHomeArranged({ stored: true, rows: [...catalog], catalog })).toBe(false);
    // Une rangée déplacée, allumée, ou une bibliothèque placée : c'est rangé.
    expect(tvHomeArranged({ stored: true, rows: [catalog[1], catalog[0], catalog[2]], catalog })).toBe(true);
    expect(tvHomeArranged({ stored: true, rows: [catalog[0], catalog[1], { key: "favorites", enabled: true }], catalog })).toBe(true);
    expect(tvHomeArranged({ stored: true, rows: [...catalog, { key: "library:films", enabled: true }], catalog })).toBe(true);
    expect(tvHomeArranged({ stored: true, rows: catalog })).toBe(true);
  });

  it("« Reprendre » est la bande de la scène, pas une rangée de plus — sauf si la scène montre autre chose", () => {
    expect(tvHomeRowShown("resume", true)).toBe(false);
    expect(tvHomeRowShown("resume", false)).toBe(true);
    expect(tvHomeRowShown("nextUp", true)).toBe(true);
  });
});
