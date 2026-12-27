import { describe, expect, it } from "vitest";
import { sectionOf } from "./forYouStore";

describe("la section de « Pour vous » d'après l'adresse", () => {
  it("ouvre « Affiner » pour `refine`, et « Pour vous » pour tout le reste", () => {
    expect(sectionOf("refine")).toBe("refine");
    expect(sectionOf(["refine", "forYou"])).toBe("refine");
    expect(sectionOf(undefined)).toBe("forYou");
    expect(sectionOf("autre")).toBe("forYou");
  });
});
