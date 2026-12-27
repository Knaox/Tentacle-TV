import { describe, expect, it } from "vitest";
import { caseFileText, settleNumbers } from "./harness";

describe("le fichier de cas de parité", () => {
  const cases = [
    { name: "un titre", input: { Name: "Épisode 10", tags: ["a", "b"], nested: { n: 7.3 } }, expected: [1, 2] },
    { name: "rien", input: null, expected: undefined },
  ];

  it("s'écrit sans indentation, un cas par ligne", () => {
    const text = caseFileText(cases);
    expect(text.split("\n")).toEqual([
      '{"cases":[',
      '{"name":"un titre","input":{"Name":"Épisode 10","tags":["a","b"],"nested":{"n":7.3}},"expected":[1,2]},',
      '{"name":"rien","input":null}',
      "]}",
      "",
    ]);
  });

  it("se relit en JSON, à l'identique", () => {
    expect(JSON.parse(caseFileText(cases))).toEqual({ cases: JSON.parse(JSON.stringify(cases)) });
    expect(JSON.parse(caseFileText([]))).toEqual({ cases: [] });
  });
});

describe("les nombres d'une machine à l'autre", () => {
  const written = { cases: [{ name: "a", input: 1, expected: { spreadDb: 2.423402144000188, heardMs: 844, name: "x" } }] };
  const told = (expected: object) => ({ cases: [{ name: "a", input: 1, expected }] });

  it("les derniers bits d'un calcul ne font pas un retard", () => {
    expect(settleNumbers(told({ spreadDb: 2.4234021440001876, heardMs: 844, name: "x" }), written)).toEqual(written);
  });

  it("un vrai écart, un entier, une clé ou un texte en font un", () => {
    for (const expected of [
      { spreadDb: 2.4235, heardMs: 844, name: "x" },
      { spreadDb: 2.423402144000188, heardMs: 845, name: "x" },
      { spreadDb: 2.423402144000188, heardMs: 844, name: "y" },
      { spreadDb: 2.423402144000188, heardMs: 844 },
      { spreadDb: 2.423402144000188, heardMs: 844, name: "x", more: 1 },
      { spreadDb: null, heardMs: 844, name: "x" },
    ]) expect(settleNumbers(told(expected), written)).not.toEqual(written);
  });

  it("l'ordre des clés et des cas reste celui de la règle", () => {
    const fresh = told({ name: "x", heardMs: 844, spreadDb: 2.4234021440001876 });
    const settled = settleNumbers(fresh, written) as { cases: unknown[] };
    expect(caseFileText(settled.cases)).not.toBe(caseFileText(written.cases));
  });
});
