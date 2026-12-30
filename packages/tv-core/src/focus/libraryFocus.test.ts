import { describe, expect, it } from "vitest";
import {
  filterFocusAfterClearAll,
  filterPillPress,
  libraryClaimAfterLoad,
  libraryClaimWall,
  libraryEntryKey,
  libraryFocusMoved,
  libraryPrefetchTarget,
  filterSheetEntryKey,
  filterSheetFocusKeys,
} from "./libraryFocus";

const on = { selected: true };
const off = { selected: false };

describe("entrée de la bibliothèque", () => {
  const base = { status: false, loading: false, items: 0, noResults: false };
  it("le panneau d'état, puis la pastille de tête au chargement, puis la première affiche, puis « Tout effacer »", () => {
    expect(libraryEntryKey({ ...base, status: true, loading: true })).toBe("status:primary");
    expect(libraryEntryKey({ ...base, loading: true })).toBe("pill:group");
    expect(libraryEntryKey({ ...base, items: 12 })).toBe("grid:0");
    expect(libraryEntryKey({ ...base, noResults: true })).toBe("empty:primary");
    expect(libraryEntryKey(base)).toBe("pill:group");
  });

  it("premier chargement : la première affiche reprend le focus à la pastille de tête, si personne n'a bougé", () => {
    const loaded = { loading: false, items: 12, moved: false, focusedKey: "pill:group" };
    expect(libraryClaimAfterLoad(loaded)).toBe("grid:0");
    expect(libraryClaimAfterLoad({ ...loaded, moved: true })).toBeNull();
    expect(libraryClaimAfterLoad({ ...loaded, loading: true })).toBeNull();
    expect(libraryClaimAfterLoad({ ...loaded, items: 0 })).toBeNull();
    expect(libraryClaimAfterLoad({ ...loaded, focusedKey: "nav:Home" })).toBeNull();
  });

  it("en rangées (la carte qui s'ouvre) : la première carte de la première rangée", () => {
    expect(libraryEntryKey({ ...base, items: 3 }, "genre:g-drame:0")).toBe("genre:g-drame:0");
    expect(libraryClaimAfterLoad({ loading: false, items: 3, moved: false, focusedKey: "pill:group" }, "genre:g-drame:0")).toBe("genre:g-drame:0");
  });

  it("seul un focus ailleurs que la pastille de tête, hors navigation, compte comme un geste", () => {
    expect(libraryFocusMoved("pill:genres", false)).toBe(true);
    expect(libraryFocusMoved("pill:group", false)).toBe(false);
    expect(libraryFocusMoved("nav:Home", true)).toBe(false);
  });
});

describe("les quatre pastilles", () => {
  it("« Au hasard » ouvre une fiche, les autres leur volet", () => {
    expect(["group", "filters", "sort", "random"].map(filterPillPress)).toEqual(["openSheet", "openSheet", "openSheet", "random"]);
  });

  it("« Tout effacer » : la première carte depuis le vide ; dans le volet, le focus ne bouge pas", () => {
    expect(filterFocusAfterClearAll("empty:primary")).toBe("grid:0");
    expect(filterFocusAfterClearAll("empty:primary", "group:genre:g:0")).toBe("group:genre:g:0");
    expect(filterFocusAfterClearAll("sheet:clear")).toBeNull();
  });
});

describe("rangée par couleur", () => {
  it("le mur qu'on vient de choisir prend le focus à la pastille, si personne n'a bougé", () => {
    const chosen = { chosen: true, ready: true, focusedKey: "pill:group" };
    expect(libraryClaimWall(chosen)).toBe("grid:0");
    expect(libraryClaimWall({ ...chosen, ready: false })).toBeNull();
    expect(libraryClaimWall({ ...chosen, chosen: false })).toBeNull();
    expect(libraryClaimWall({ ...chosen, focusedKey: "pill:sort" })).toBeNull();
  });
});

describe("les volets", () => {
  const menu = { kind: "menu", rows: [{ key: "status" }, { key: "favorites" }, { key: "genres" }] } as const;

  it("une liste s'ouvre sur ce qui est retenu, sinon sur le premier choix", () => {
    expect(filterSheetEntryKey({ kind: "choice", options: [off, on, off] })).toBe("sheet:option:1");
    expect(filterSheetEntryKey({ kind: "choice", options: [off, off] })).toBe("sheet:option:0");
  });

  it("« Filtrer » s'ouvre sur sa première ligne, et se retrouve sur celle dont on referme la liste", () => {
    expect(filterSheetEntryKey(menu)).toBe("sheet:row:status");
    expect(filterSheetEntryKey(menu, "genres")).toBe("sheet:row:genres");
    expect(filterSheetEntryKey(menu, "inconnu")).toBe("sheet:row:status");
  });

  it("toutes les clés focalisables, le pied au bout", () => {
    expect(filterSheetFocusKeys(menu)).toEqual(["sheet:row:status", "sheet:row:favorites", "sheet:row:genres", "sheet:apply", "sheet:clear"]);
    expect(filterSheetFocusKeys({ kind: "choice", options: [off, on] })).toEqual(["sheet:option:0", "sheet:option:1"]);
  });
});

describe("préchargement depuis la navigation", () => {
  it("seule une entrée de bibliothèque se prépare", () => {
    expect(libraryPrefetchTarget("nav:Library_abc")).toBe("abc");
    expect(libraryPrefetchTarget("nav:Home")).toBeNull();
    expect(libraryPrefetchTarget("grid:0")).toBeNull();
  });
});
