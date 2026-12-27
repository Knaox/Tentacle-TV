import { describe, expect, it } from "vitest";
import { lastOf, withLast } from "./lastShell";

describe("la coquille naît comme elle était", () => {
  it("rend à chaque compte ce qu'il voyait, et rien à un nouveau", () => {
    const raw = withLast(withLast(null, "a", "onDevice", true), "b", "onDevice", false);
    expect([lastOf(raw, "a", "onDevice"), lastOf(raw, "b", "onDevice"), lastOf(raw, "c", "onDevice")]).toEqual([true, false, undefined]);
  });

  it("n'écrit que ce qui change, et garde les autres pièces du compte", () => {
    const raw = withLast(null, "a", "onDevice", true);
    expect(withLast(raw, "a", "onDevice", true)).toBeNull();
    const more = withLast(raw, "a", "extensions", { label: "Vigie" });
    expect([lastOf(more, "a", "onDevice"), lastOf(more, "a", "extensions")]).toEqual([true, { label: "Vigie" }]);
  });

  it("oublie les comptes les plus anciens", () => {
    let raw: string | null = null;
    for (const owner of ["a", "b", "c", "d", "e", "f", "g"]) raw = withLast(raw, owner, "thin", true);
    expect([lastOf(raw, "a", "thin"), lastOf(raw, "b", "thin"), lastOf(raw, "g", "thin")]).toEqual([undefined, true, true]);
  });

  it("ne tombe pas sur un texte illisible", () => {
    expect(lastOf("{", "a", "thin")).toBeUndefined();
    expect(lastOf("[1]", "a", "thin")).toBeUndefined();
    expect(withLast("{", "a", "thin", true)).toBe('{"a":{"thin":true}}');
  });
});
