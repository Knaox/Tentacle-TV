import { describe, expect, it } from "vitest";
import { OPEN_CARD_MOTION } from "../cards/openCard";
import { REPEAT_PACING } from "../input/repeatPacing";
import { FOCUS_REST_MS } from "./focusRest";

describe("un focus posé, un focus qui passe", () => {
  it("aucun pas d'une flèche tenue ne passe pour un arrêt, pas même le premier et le plus lent", () => {
    expect(FOCUS_REST_MS).toBeGreaterThan(REPEAT_PACING.startIntervalMs);
  });

  it("ce qui se prépare part avant que la carte ne s'ouvre", () => {
    expect(FOCUS_REST_MS).toBeLessThan(OPEN_CARD_MOTION.delayMs);
  });
});
