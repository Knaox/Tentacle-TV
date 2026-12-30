import { describe, expect, it } from "vitest";
import { GENRE_HOLD_KEY, genreClaim, genreEntryKey } from "./genreFocus";

describe("parcourir un genre", () => {
  it("s'ouvre sur la première affiche ; en attendant, sur « Trier » ; en panne, sur son bouton", () => {
    expect(genreEntryKey({ stopped: false, items: 16 })).toBe("grid:0");
    expect(genreEntryKey({ stopped: false, items: 0 })).toBe("pill:sort");
    expect(genreEntryKey({ stopped: true, items: 0 })).toBe("status:primary");
  });

  it("la première affiche reprend le focus que « Trier » tenait, si personne n'a bougé", () => {
    const arrived = { stopped: false, items: 16, moved: false, focusedKey: GENRE_HOLD_KEY };
    expect(genreClaim(arrived)).toBe("grid:0");
    expect(genreClaim({ ...arrived, items: 0, stopped: true })).toBe("status:primary");
    expect(genreClaim({ ...arrived, items: 0 })).toBeNull();
    expect(genreClaim({ ...arrived, moved: true })).toBeNull();
    expect(genreClaim({ ...arrived, focusedKey: "nav:Search" })).toBeNull();
  });
});
