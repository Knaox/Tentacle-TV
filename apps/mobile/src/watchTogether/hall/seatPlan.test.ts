import { describe, expect, it } from "vitest";
import { SEAT_GAP, seatPlan } from "./seatPlan";

describe("le plan de la salle", () => {
  it("tient cinq places sur une rangée d'un petit téléphone, et un fauteuil ne grossit pas sans fin", () => {
    expect(seatPlan(5, 335, 96)).toEqual({ perRow: 5, width: 62 });
    expect(seatPlan(2, 335, 96)).toEqual({ perRow: 2, width: 96 });
  });

  it("partage les rangées au plus juste", () => {
    expect(seatPlan(7, 335, 96).perRow).toBe(4);
    expect(seatPlan(12, 335, 96).perRow).toBe(4);
  });

  it("ne déborde jamais", () => {
    for (let seats = 1; seats <= 40; seats++) for (const room of [280, 335, 390, 700]) {
      const { perRow, width } = seatPlan(seats, room, 112);
      expect(perRow * width + (perRow - 1) * SEAT_GAP).toBeLessThanOrEqual(room);
      expect(width).toBeGreaterThanOrEqual(62);
    }
  });
});
