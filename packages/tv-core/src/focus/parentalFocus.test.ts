import { describe, expect, it } from "vitest";
import { parentalAgeOptionKey, parentalEntryKey, parentalGuardedKeys, parentalLibraryRowKey } from "./parentalFocus";

describe("parentalEntryKey", () => {
  it("le palier retenu d'abord", () => {
    expect(parentalEntryKey({ ageKey: "age:12", libraryCount: 3 })).toBe(parentalAgeOptionKey("age:12"));
  });

  it("sans âge (serveur qui ne le permet pas) : la première bibliothèque", () => {
    expect(parentalEntryKey({ ageKey: null, libraryCount: 3 })).toBe(parentalLibraryRowKey(0));
  });

  it("ni l'un ni l'autre : l'ancre, pour que Retour recule au lieu de quitter l'app", () => {
    expect(parentalEntryKey({ ageKey: null, libraryCount: 0 })).toBe("status:anchor");
  });
});

describe("parentalGuardedKeys", () => {
  it("garde chaque palier, le réglage fait ailleurs et les lignes", () => {
    const keys = parentalGuardedKeys();
    expect(keys).toEqual(expect.arrayContaining([parentalAgeOptionKey("age:0"), parentalAgeOptionKey("none"), parentalAgeOptionKey("custom"), parentalLibraryRowKey(0)]));
  });
});
