import { describe, expect, it } from "vitest";
import { hasAll, toggled } from "./useSelection";

describe("choisir des titres prêts", () => {
  it("une série entre et sort d'un bloc ; à moitié choisie, elle se complète", () => {
    const some = toggled(new Set([1]), [1, 2, 3]);
    expect([...some].sort()).toEqual([1, 2, 3]);
    expect([...toggled(some, [1, 2, 3])]).toEqual([]);
    expect([...toggled(some, [2])].sort()).toEqual([1, 3]);
  });
  it("rien à choisir n'est pas « tout est choisi »", () => {
    expect(hasAll(new Set(), [])).toBe(false);
  });
});
