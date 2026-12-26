import { describe, expect, it } from "vitest";
import { liftOutcome, turnOffset, turnOutcome } from "./miniRules";

describe("les gestes du mini-lecteur", () => {
  it("glisser à gauche, le suivant ; à droite, le précédent", () => {
    expect([turnOutcome(-120, 0, true), turnOutcome(120, 0, true), turnOutcome(-40, 0, true)]).toEqual(["next", "previous", "stay"]);
  });

  it("un geste court et vif vaut un long", () => {
    expect(turnOutcome(-30, -700, true)).toBe("next");
    expect(turnOutcome(-100, 500, true)).toBe("stay");
  });

  it("au bout de la file, il résiste et ne change rien", () => {
    expect(turnOutcome(-300, -900, false)).toBe("stay");
    expect(Math.abs(turnOffset(-100, false))).toBeLessThan(20);
    expect(turnOffset(100, false)).toBe(100);
  });

  it("vers le bas arrête, vers le haut ouvre, un tremblement ne fait rien", () => {
    expect([liftOutcome(70, 0), liftOutcome(20, 400), liftOutcome(-30, 0), liftOutcome(8, 0)]).toEqual(["stop", "stop", "open", "stay"]);
  });
});
