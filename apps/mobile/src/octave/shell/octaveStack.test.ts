import { describe, expect, it } from "vitest";
import { octaveStackDepth } from "./octaveStack";

const octave = (...pages: string[]) => ({ name: "octave", state: { index: pages.length - 1, routes: pages.map((name) => ({ name })) } });

describe("la pile d'Octave", () => {
  it("ne compte que ses pages, pas les films en dessous", () => {
    expect(octaveStackDepth({ index: 1, routes: [{ name: "(tabs)" }, octave("album/[id]")] })).toBe(1);
    expect(octaveStackDepth({ index: 2, routes: [{ name: "(tabs)" }, { name: "media/[id]" }, octave("album/[id]", "artist/[id]")] })).toBe(2);
    expect(octaveStackDepth({ index: 0, routes: [octave("index", "album/[id]")] })).toBe(2);
  });

  it("vaut zéro hors d'Octave, une page tant que la pile ne s'est pas montée", () => {
    expect(octaveStackDepth(undefined)).toBe(0);
    expect(octaveStackDepth({ index: 0, routes: [{ name: "(tabs)" }] })).toBe(0);
    expect(octaveStackDepth({ routes: [{ name: "(tabs)" }, { name: "octave" }] })).toBe(1);
  });
});
