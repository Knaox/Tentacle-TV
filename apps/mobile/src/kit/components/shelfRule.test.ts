import { describe, expect, it } from "vitest";
import { PEEK, shelfCard } from "./shelfRule";

describe("la largeur d'une fiche de reprise", () => {
  it("montre un compte rond de fiches, et un bout franc de la suivante", () => {
    for (const [width, left, gap, target] of [[320, 20, 12, 158], [393, 20, 12, 158], [440, 20, 12, 158], [820, 120, 16, 196], [1024, 120, 16, 196]] as const) {
      const card = shelfCard(width - left, gap, target);
      const whole = Math.floor((width - left) / (card + gap));
      const part = (width - left - whole * (card + gap)) / card;
      expect(part).toBeGreaterThan(PEEK - 0.04);
      expect(part).toBeLessThan(PEEK + 0.04);
      expect(card).toBeGreaterThan(110);
    }
  });
  it("sur un téléphone, deux fiches entières : la capture de Damien n'en montrait qu'une", () => {
    expect(Math.floor((440 - 20 + 12) / (shelfCard(420, 12, 158) + 12))).toBe(2);
  });
});
