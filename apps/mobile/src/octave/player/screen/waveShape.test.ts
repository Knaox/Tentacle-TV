import { describe, expect, it } from "vitest";
import { barsPlayed, waveShape } from "./waveShape";

describe("la vague d'un titre", () => {
  it("est la même à chaque fois, et diffère d'un titre à l'autre", () => {
    expect(waveShape("jellyfin:1", 62)).toEqual(waveShape("jellyfin:1", 62));
    expect(waveShape("jellyfin:1", 62)).not.toEqual(waveShape("jellyfin:2", 62));
  });

  it("chaque barre se voit et tient dans la bande", () => {
    for (const height of waveShape("un titre", 90)) {
      expect(height).toBeGreaterThanOrEqual(0.08);
      expect(height).toBeLessThanOrEqual(1);
    }
  });
});

describe("les barres passées", () => {
  it("suivent la position, bornées au titre", () => {
    expect(barsPlayed(0, 200_000, 62)).toBe(0);
    expect(barsPlayed(100_000, 200_000, 62)).toBe(31);
    expect(barsPlayed(900_000, 200_000, 62)).toBe(62);
  });

  it("sans durée connue, aucune", () => {
    expect(barsPlayed(40_000, null, 62)).toBe(0);
    expect(barsPlayed(40_000, 0, 62)).toBe(0);
  });
});
