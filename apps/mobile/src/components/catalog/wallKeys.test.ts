import { describe, expect, it } from "vitest";
import { bandAt, rowsAt, withTail } from "./wallKeys";

describe("l'ordre montré d'un mur", () => {
  it("ne bouge pas sous le doigt : la suite se pose après", () => {
    expect(withTail(["b", "a"], ["a", "c", "b", "d"])).toEqual(["b", "a", "c", "d"]);
  });
  it("oublie un titre qui n'y est plus", () => {
    expect(withTail(["b", "parti", "a"], ["a", "b"])).toEqual(["b", "a"]);
    expect(withTail([], ["a"])).toEqual(["a"]);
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
