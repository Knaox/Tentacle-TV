import { describe, expect, it } from "vitest";
import { caseFileText } from "./harness";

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
