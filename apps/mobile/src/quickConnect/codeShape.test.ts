import { describe, expect, it } from "vitest";
import { clock, lastDigitTyped, spaced, spelled } from "./codeShape";

describe("l'allure d'un code", () => {
  it("se lit comme on le recopie", () => {
    expect([spaced("482913"), spaced("K7QF2M9H"), spaced("K7M2")]).toEqual(["482 913", "K7QF-2M9H", "K7M2"]);
    expect(spelled("482")).toBe("4 8 2");
    expect([clock(180), clock(65), clock(0)]).toEqual(["3:00", "1:05", "0:00"]);
  });

  it("part au dernier chiffre, une fois", () => {
    expect(lastDigitTyped("48291", "482913", 6)).toBe(true);
    expect(lastDigitTyped("", "482 913", 6)).toBe(true);
    // Un espace ajouté, une correction, des lettres : rien ne repart tout seul.
    expect(lastDigitTyped("482913", "482 913", 6)).toBe(false);
    expect(lastDigitTyped("4829133", "482913", 6)).toBe(false);
    expect(lastDigitTyped("K7QF2", "K7QF2M", 6)).toBe(false);
  });
});
