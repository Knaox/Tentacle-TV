import { describe, expect, it } from "vitest";
import { NO_DRAG, placeOnLeave } from "./scrollLeave";

describe("quitter une page qui défile", () => {
  it("un geste parti juste après l'appui qui ouvre un film ne déplace pas la page", () => {
    // Le doigt encore posé, puis l'élan après lui.
    expect(placeOnLeave(1_300, 140, 1_290, { from: 0, at: 1_000, down: true })).toBe(0);
    expect(placeOnLeave(1_500, 420, 1_490, { from: 85, at: 1_000, down: false })).toBe(85);
  });

  it("une page lancée depuis plus longtemps s'arrête où elle est", () => {
    expect(placeOnLeave(3_000, 900, 2_995, { from: 0, at: 1_000, down: false })).toBe(900);
  });

  it("une page posée ne bouge pas, même quittée juste après un geste", () => {
    expect(placeOnLeave(1_500, 300, 1_300, { from: 0, at: 1_000, down: false })).toBeNull();
    expect(placeOnLeave(1_500, 0, -Infinity, NO_DRAG)).toBeNull();
  });

  it("une page tirée vers le bas se repose en haut", () => {
    expect(placeOnLeave(9_000, -60, 8_990, { from: 0, at: 1_000, down: true })).toBe(0);
  });
});
