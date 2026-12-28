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

  it("le premier nom ne touche jamais l'heure : sa bande grandit, six profils tiennent encore, sept défilent", () => {
    const room = { width: 402, height: 874 - 102 - 34 };
    for (const count of [5, 6, 7]) {
      const { boxes, length } = bandsOf(count, room, false, 62);
      expect(boxes[0].height - 62).toBeGreaterThanOrEqual(96);
      boxes.forEach((box, i) => { if (i > 0) expect(box.y).toBeCloseTo(boxes[i - 1].y + boxes[i - 1].height); });
      expect(boxes.at(-1)!.y + boxes.at(-1)!.height).toBeCloseTo(length);
      if (count < 7) expect(length).toBeCloseTo(room.height);
      else {
        expect(length).toBeGreaterThan(room.height);
        // La bande que le pied coupe se devine : on sait qu'il y a d'autres profils.
        const cut = boxes.find((box) => box.y + box.height > room.height + 1)!;
        expect((room.height - cut.y) / cut.height).toBeCloseTo(0.42);
      }
    }
    // Deux profils : la place ne manque pas, elles restent égales.
    expect(new Set(bandsOf(2, room, false, 62).boxes.map(({ height }) => height)).size).toBe(1);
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
