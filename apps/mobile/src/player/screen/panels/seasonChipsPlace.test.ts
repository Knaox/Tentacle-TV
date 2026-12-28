import { describe, expect, it } from "vitest";
import { chipLight, chipOffset } from "./seasonChipsPlace";

describe("la rangée des saisons du lecteur", () => {
  it("amène la saison en cours tout entière dans la vue", () => {
    // La capture de Damien : quatre saisons, la quatrième coupée par le bord d'un panneau de 350.
    const chip = { x: 278, width: 80 };
    const offset = chipOffset(chip, 350, 278 + 80 + 20);
    expect(chip.x - offset).toBeGreaterThanOrEqual(0);
    expect(chip.x + chip.width - offset).toBeLessThanOrEqual(350);
  });
  it("ne dépasse pas les bouts", () => {
    expect(chipOffset({ x: 20, width: 80 }, 350, 900)).toBe(0);
    expect(chipOffset({ x: 800, width: 80 }, 350, 900)).toBe(550);
    expect(chipOffset({ x: 100, width: 80 }, 350, 200)).toBe(0);
  });
  it("efface une puce à mesure que le bord la coupe", () => {
    expect(chipLight(20, 80, 350)).toBe(1);
    expect(chipLight(310, 80, 350)).toBeCloseTo(0.25);
    expect(chipLight(-40, 80, 350)).toBeCloseTo(0.25);
    expect(chipLight(345, 80, 350)).toBe(0);
  });
});
