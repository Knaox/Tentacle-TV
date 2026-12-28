import { describe, expect, it } from "vitest";
import { bandAt, bestOrder, createSteady, ghostRow, rowsAt, slotOf, spotAt, withTail } from "./wallKeys";

describe("l'ordre montré d'un mur", () => {
  it("ne bouge pas sous le doigt : la suite se pose après", () => {
    expect(withTail(["b", "a"], ["a", "c", "b", "d"])).toEqual(["b", "a", "c", "d"]);
  });
  it("oublie un titre qui n'y est plus", () => {
    expect(withTail(["b", "parti", "a"], ["a", "b"])).toEqual(["b", "a"]);
    expect(withTail([], ["a"])).toEqual(["a"]);
  });
  it("tenu sans avoir changé, c'est le même : rien ne se redessine", () => {
    const order = ["a", "b"];
    expect(withTail(order, order)).toBe(order);
  });
});

describe("un mur relu derrière ce qu'on montre", () => {
  const order = (keys: string[], wants: string[]) => ({ keys, wants });
  it("garde l'ordre appris depuis la réponse, tant qu'il range les mêmes titres", () => {
    const own = order(["a", "b", "c"], ["a.jpg", "b.jpg", "c.jpg"]);
    const learnt = order(["c", "a", "b"], []);
    expect(bestOrder(own, learnt)).toBe(learnt);
    expect(bestOrder(own, null)).toBe(own);
    // Un ajout, ou un titre remplacé : l'ordre d'avant ne vaut plus.
    expect(bestOrder(order(["a", "b", "c", "d"], ["d.jpg"]), learnt)?.keys).toHaveLength(4);
    expect(bestOrder(order(["a", "b", "z"], []), learnt)?.keys).toEqual(["a", "b", "z"]);
    // La réponse en sait plus que l'ordre d'hier.
    const known = order(["b", "a", "c"], []);
    expect(bestOrder(known, own)).toBe(known);
  });
  it("ne redessine que les titres qui ont bougé", () => {
    const steady = createSteady<{ key: string; watched: boolean }>();
    const first = steady.tiles([{ key: "a", watched: false }, { key: "b", watched: false }]);
    expect(steady.tiles([{ key: "a", watched: false }, { key: "b", watched: false }])).toBe(first);
    const second = steady.tiles([{ key: "a", watched: false }, { key: "b", watched: true }]);
    expect(second).not.toBe(first);
    expect(second.get("a")).toBe(first.get("a"));
    expect(second.get("b")).toEqual({ key: "b", watched: true });
    // Les mêmes, autrement rangés : l'ordre de la réponse se voit dans les autres tris.
    expect([...steady.tiles([{ key: "b", watched: true }, { key: "a", watched: false }]).keys()]).toEqual(["b", "a"]);
    const keys = steady.keys(["a", "b"]);
    expect(steady.keys(["a", "b"])).toBe(keys);
    expect(steady.keys(["b", "a"])).toEqual(["b", "a"]);
  });
});

describe("les rangées montées", () => {
  it("ne montent que ce qui approche de l'écran, même pour trois mille titres", () => {
    const top = rowsAt(0, 300, 800, 180, 1000);
    expect(top.from).toBe(0);
    expect(top.to).toBeLessThan(14);
    const deep = rowsAt(90_000, 300, 800, 180, 1000);
    expect(deep.from).toBeGreaterThan(480);
    expect(deep.to - deep.from).toBeLessThan(20);
    expect(deep.from % 2).toBe(0);
  });
  it("vont jusqu'à la dernière, et n'inventent rien", () => {
    expect(rowsAt(1e9, 0, 800, 180, 7)).toEqual({ from: 7, to: 7 });
    expect(rowsAt(0, 0, 800, 180, 3)).toEqual({ from: 0, to: 3 });
    expect(rowsAt(0, 0, 800, 180, 0)).toEqual({ from: 0, to: 0 });
  });
});

describe("le trait sous le doigt", () => {
  it("suit le ruban, et s'arrête au dernier titre lu", () => {
    expect(bandAt(0, 20, 20)).toBe(0);
    expect(bandAt(0.5, 20, 20)).toBe(10);
    expect(bandAt(1, 20, 20)).toBe(19);
    expect(bandAt(0.9, 5, 20)).toBe(4);
    expect(bandAt(0.5, 0, 20)).toBe(-1);
  });
});

describe("les emplacements d'un mur", () => {
  it("couvrent toujours l'écran, et ne changent de rangée que pour rentrer de l'autre côté", () => {
    const rows = (first: number) => Array.from({ length: 6 }, (_, at) => ghostRow(at, first, 6));
    for (const first of [0, 1, 5, 6, 997]) expect([...rows(first)].sort((a, b) => a - b)).toEqual([0, 1, 2, 3, 4, 5].map((at) => first + at));
    // Une rangée de défilement : une seule change de place.
    expect(rows(41).filter((row, at) => row !== rows(40)[at])).toEqual([46]);
  });
});

describe("le bord à repères", () => {
  // Quatre « # », un seul « A », quinze « B ».
  const starts = [0, 4, 5];
  it("donne à chaque repère la même place, et parcourt ses titres", () => {
    expect(spotAt(0, starts, 20)).toBe(0);
    expect(spotAt(0.34, starts, 20)).toBe(4);
    expect(spotAt(0.66, starts, 20)).toBe(4);
    expect(spotAt(0.67, starts, 20)).toBe(5);
    expect(spotAt(1, starts, 20)).toBe(19);
  });
  it("ne sort jamais du mur", () => {
    expect(spotAt(-3, starts, 20)).toBe(0);
    expect(spotAt(9, starts, 20)).toBe(19);
    expect(spotAt(0.5, [], 20)).toBe(-1);
    expect(spotAt(0.5, [0], 0)).toBe(-1);
  });
  it("retrouve le repère d'un titre", () => {
    expect([0, 3, 4, 5, 19].map((index) => slotOf(index, starts))).toEqual([0, 0, 1, 2, 2]);
  });
});
