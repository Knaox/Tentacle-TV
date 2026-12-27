import { describe, expect, it } from "vitest";
import { layoutNames, NAME } from "./names";

const EIGHT = ["Films", "Séries", "Animés", "Documentaires", "Concerts", "Films de famille", "Courts métrages", "Spectacles"];

describe("la ligne des noms de bibliothèques", () => {
  it("deux noms courts tiennent : la ligne ne bouge pas", () => {
    const { names, rests } = layoutNames(["Films", "Séries"], 335, 1);
    expect(rests).toEqual([0, 0]);
    expect(names[1].x + names[1].width).toBeLessThan(335);
    expect(names.every((name) => name.size === NAME.size)).toBe(true);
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
  it("un nom démesuré rapetisse, puis se coupe : il laisse voir son voisin", () => {
    const long = "Captations de spectacles vivants et opéras du monde entier";
    const { names } = layoutNames([long, "Films"], 335, 1);
    expect(names[0].size).toBeLessThanOrEqual(NAME.least + 1);
    expect(names[1].x).toBeLessThan(335);
    expect(layoutNames([long], 335, 1).names[0].width).toBeLessThanOrEqual(335);
  });
});
