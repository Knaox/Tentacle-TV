import { describe, expect, it } from "vitest";
import { leadOf } from "./leadRule";

const file = ["head", "a", "b", "c", "d", "e"];

describe("de combien la file a avancé au-dessus de ce qu'on regarde", () => {
  it("un titre s'est lancé : un rang, où que l'on soit plus bas", () => {
    expect(leadOf(file, ["head", "b", "c", "d", "e"], 3.4)).toBe(1);
    // Il était lui-même la première ligne visible : la suivante répond pour lui.
    expect(leadOf(file, ["head", "b", "c", "d", "e"], 1.2)).toBe(1);
  });
  it("au début de la file, rien n'est retenu : on la voit avancer", () => {
    expect(leadOf(file, ["head", "b", "c", "d", "e"], 0.9)).toBe(0);
  });
  it("un changement plus bas ne déplace rien ici", () => {
    expect(leadOf(file, ["head", "a", "b", "c", "e"], 2)).toBe(0);
    expect(leadOf(file, [...file, "f"], 2)).toBe(0);
  });
  it("« précédent » remet un titre en tête : un rang dans l'autre sens", () => {
    expect(leadOf(file, ["head", "z", "a", "b", "c", "d", "e"], 3)).toBe(-1);
  });
  it("une autre file : on ne retient rien", () => {
    expect(leadOf(file, ["x", "y"], 3)).toBe(0);
    expect(leadOf(file, [], 3)).toBe(0);
  });
});
