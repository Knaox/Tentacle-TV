import { describe, expect, it } from "vitest";
import { oldestFirst, personEntryKey } from "./personFocus";

describe("la page d'une personne", () => {
  it("on entre par son premier titre, « Réessayer », ou la sortie d'une page vide", () => {
    expect(personEntryKey({ failed: false, items: 3 })).toBe("person:0");
    expect(personEntryKey({ failed: true, items: null })).toBe("status:primary");
    expect(personEntryKey({ failed: false, items: 0 })).toBe("empty:primary");
  });

  it("elle se charge : aucune entrée", () => {
    expect(personEntryKey({ failed: false, items: null })).toBeNull();
  });

  it("du plus ancien au plus récent, les titres sans date à la fin", () => {
    const items = [{ id: "c", ProductionYear: 1963 }, { id: "x" }, { id: "a", ProductionYear: 1940 }, { id: "b", ProductionYear: 1959 }, { id: "y", ProductionYear: null }];
    expect(oldestFirst(items).map((item) => item.id)).toEqual(["a", "b", "c", "x", "y"]);
  });
});
