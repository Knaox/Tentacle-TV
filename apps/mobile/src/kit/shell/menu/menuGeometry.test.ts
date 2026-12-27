import { describe, expect, it } from "vitest";
import type { SheetRoom } from "../sheet/sheetGeometry";
import { MENU, menuBox } from "./menuGeometry";

const small: SheetRoom = { width: 375, height: 667, safeTop: 20, safeBottom: 0, safeRight: 0, keyboard: 0 };
const pad: SheetRoom = { width: 1180, height: 820, safeTop: 24, safeBottom: 20, safeRight: 0, keyboard: 0 };
const size = 42;

describe("où se pose un menu", () => {
  it("sous un bouton de l'en-tête, contre le bord droit, sans le couvrir", () => {
    const bell = { x: 317, y: 24, w: size, h: size };
    const box = menuBox(bell, 220, small);
    expect(box.x + box.w).toBe(bell.x + bell.w);
    expect(box.y).toBe(bell.y + bell.h + MENU.gap);
    expect(box.scrolls).toBe(false);
  });
  it("un bouton à gauche : il s'aligne à gauche", () => {
    expect(menuBox({ x: 16, y: 24, w: size, h: size }, 220, small).x).toBe(16);
  });
  it("au-dessus de la barre du bas quand la place manque dessous", () => {
    const tab = { x: 200, y: 600, w: 60, h: 54 };
    const box = menuBox(tab, 260, small);
    expect(box.y + box.h).toBe(tab.y - MENU.gap);
  });
  it("ne sort jamais de l'écran, où que soit le bouton", () => {
    for (const room of [small, pad, { ...small, keyboard: 300 }]) {
      for (let x = 0; x <= room.width - size; x += 37) for (let y = 0; y <= room.height - size; y += 41) for (const tall of [60, 300, 2000]) {
        const box = menuBox({ x, y, w: size, h: size }, tall, room);
        expect(box.x).toBeGreaterThanOrEqual(MENU.edge);
        expect(box.x + box.w).toBeLessThanOrEqual(room.width - MENU.edge);
        if (box.h > 0) expect(box.y + box.h).toBeLessThanOrEqual(Math.max(room.height - MENU.edge, y));
      }
    }
  });
  it("trop de lignes : il se borne à la place, et défile", () => {
    const box = menuBox({ x: 317, y: 24, w: size, h: size }, 2000, small);
    expect(box.scrolls).toBe(true);
    expect(box.y + box.h).toBeLessThanOrEqual(small.height - MENU.edge);
  });
});
