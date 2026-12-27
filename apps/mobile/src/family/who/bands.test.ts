import { describe, expect, it } from "vitest";
import { FOCUS, bandsOf, coverOf, shrinkTo } from "./bands";

const PHONE = { width: 402, height: 874 };
const PAD = { width: 1210, height: 834 };

describe("les bandes de « Qui regarde ? »", () => {
  it("cinq profils se partagent l'écran, bord à bord", () => {
    const phone = bandsOf(5, PHONE, false);
    expect(phone.length).toBeCloseTo(874);
    expect(phone.boxes[4]).toEqual({ x: 0, y: phone.boxes[4].y, width: 402, height: 874 / 5 });
    const pad = bandsOf(5, PAD, true);
    expect(pad.boxes.every((box) => box.height === 834 && Math.abs(box.width - 242) < 0.01)).toBe(true);
  });

  it("vingt profils défilent : un visage reste reconnaissable", () => {
    expect(bandsOf(20, PHONE, false).length).toBeGreaterThan(PHONE.height);
    expect(bandsOf(20, PAD, true).length).toBeGreaterThan(PAD.width);
  });

  it("le portrait plein écran, rétréci, retombe au pixel sur sa bande", () => {
    for (const [screen, pad, focus] of [[PHONE, false, FOCUS.band], [PAD, true, FOCUS.column]] as const) {
      for (const box of bandsOf(5, screen, pad).boxes) {
        const { scale, x, y } = shrinkTo(box, screen, focus);
        const full = coverOf({ x: 0, y: 0, ...screen }, focus);
        const at = (value: number, middle: number, move: number) => middle + scale * (value - middle) + move;
        const goal = coverOf(box, focus);
        expect(at(full.x, screen.width / 2, x)).toBeCloseTo(goal.x);
        expect(at(full.y, screen.height / 2, y)).toBeCloseTo(goal.y);
        expect(full.side * scale).toBeCloseTo(goal.side);
      }
    }
  });
});
