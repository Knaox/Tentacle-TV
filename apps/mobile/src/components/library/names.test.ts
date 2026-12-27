import { describe, expect, it } from "vitest";
import { layoutNames, NAME } from "./names";

const EIGHT = ["Films", "Séries", "Animés", "Documentaires", "Concerts", "Films de famille", "Courts métrages", "Spectacles"];

describe("la ligne des noms de bibliothèques", () => {
  it("deux noms courts tiennent : la ligne ne bouge pas", () => {
    const { names, rests } = layoutNames(["Films", "Séries"], 335, 1);
    expect(rests).toEqual([0, 0]);
    expect(names[1].x + names[1].width).toBeLessThan(335);
    expect(names.every((name) => name.size === NAME.size && name.lines.length === 1)).toBe(true);
  });
  it("huit : chacun se pose entier entre les marges, et la ligne s'arrête au dernier", () => {
    const { names, rests } = layoutNames(EIGHT, 335, 0.954);
    names.forEach((name, i) => {
      expect(name.x).toBeGreaterThanOrEqual(rests[i]);
      expect(name.x + name.width).toBeLessThanOrEqual(rests[i] + 335 + 0.01);
    });
    const last = names[names.length - 1];
    expect(rests[rests.length - 1]).toBeCloseTo(last.x + last.width - 335, 3);
  });
  it("un nom long prend deux lignes dans la même hauteur, et laisse voir son voisin", () => {
    const { names } = layoutNames(["Documentaires animaliers et grands voyages", "Films"], 335, 1);
    expect(names[0].lines).toEqual(["Documentaires animaliers", "et grands voyages"]);
    expect(names[0].size * 2).toBeLessThanOrEqual(54);
    expect(names[1].x).toBeLessThan(335);
  });
  it("un nom démesuré, ou d'un seul mot sans fin, reste dans la page", () => {
    for (const label of ["Captations de spectacles vivants, d'opéras et de concerts donnés dans le monde entier depuis 1950", "Donaudampfschifffahrtselektrizitätenhauptbetriebswerk"]) {
      const [name] = layoutNames([label], 335, 1).names;
      expect(name.width).toBeLessThanOrEqual(335);
      expect(name.size).toBeGreaterThanOrEqual(NAME.floor);
      expect(name.lines.length).toBeLessThanOrEqual(2);
    }
  });
});
