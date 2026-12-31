import { describe, expect, it } from "vitest";
import { boolOf, listOf, numberOf, rangeOf, shownNumber } from "./values";

describe("la valeur d'un champ", () => {
  it("se lit sans rien croire", () => {
    expect([numberOf("6,5"), numberOf(" 12 "), numberOf("abc"), numberOf("")]).toEqual([6.5, 12, null, null]);
    expect([listOf("8,337"), listOf(["a"]), listOf(null)]).toEqual([["8", "337"], ["a"], []]);
    expect([boolOf("1"), boolOf(true), boolOf(""), boolOf(null)]).toEqual([true, true, false, false]);
    expect(rangeOf([2020, 1990], { min: 1900, max: 2010 })).toEqual([1990, 2010]);
    expect(rangeOf(null, { min: 0, max: 10 })).toEqual([0, 10]);
    expect([shownNumber(6.5, "fr"), shownNumber(6.5, "en"), shownNumber(7, "fr")]).toEqual(["6,5", "6.5", "7"]);
  });
});
