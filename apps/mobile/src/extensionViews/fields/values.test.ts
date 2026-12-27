import { describe, expect, it } from "vitest";
import type { ViewField } from "../types";
import { boolOf, listOf, missesOne, numberOf, rangeOf, sentValues, shownNumber } from "./values";

const field = (kind: ViewField["kind"], key: string, extra: Partial<ViewField> = {}): ViewField => ({
  key, kind, label: key, hint: null, placeholder: null, required: false, value: null, secretSet: false, options: [], min: null, max: null, step: null, debounceMs: null, change: null, ...extra,
});

describe("la valeur d'un champ", () => {
  it("se lit sans rien croire", () => {
    expect([numberOf("6,5"), numberOf(" 12 "), numberOf("abc"), numberOf("")]).toEqual([6.5, 12, null, null]);
    expect([listOf("8,337"), listOf(["a"]), listOf(null)]).toEqual([["8", "337"], ["a"], []]);
    expect([boolOf("1"), boolOf(true), boolOf(""), boolOf(null)]).toEqual([true, true, false, false]);
    expect(rangeOf([2020, 1990], { min: 1900, max: 2010 })).toEqual([1990, 2010]);
    expect(rangeOf(null, { min: 0, max: 10 })).toEqual([0, 10]);
    expect([shownNumber(6.5, "fr"), shownNumber(6.5, "en"), shownNumber(7, "fr")]).toEqual(["6,5", "6.5", "7"]);
  });
  it("part avec l'envoi : un nombre en nombre, un secret vide jamais", () => {
    const fields = [field("number", "n"), field("secret", "key", { secretSet: true }), field("text", "name", { value: "Pain" })];
    expect(sentValues(fields, { n: "4,5" })).toEqual({ n: 4.5, name: "Pain" });
  });
  it("une réponse obligatoire manque ; un secret déjà enregistré n'est pas à redonner", () => {
    expect(missesOne([field("text", "a", { required: true })], {})).toBe(true);
    expect(missesOne([field("text", "a", { required: true })], { a: "x" })).toBe(false);
    expect(missesOne([field("secret", "k", { required: true, secretSet: true })], {})).toBe(false);
  });
});
