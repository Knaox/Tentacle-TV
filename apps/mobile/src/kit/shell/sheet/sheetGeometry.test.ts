import { describe, expect, it } from "vitest";
import { sheetCloses, sheetFrame, sheetTravel, type SheetRoom } from "./sheetGeometry";

const phone: SheetRoom = { width: 393, height: 852, safeTop: 59, safeBottom: 34, safeRight: 0, keyboard: 0 };
const lying: SheetRoom = { ...phone, width: 852, height: 393, safeTop: 0, safeRight: 62 };
const pad: SheetRoom = { width: 1180, height: 820, safeTop: 24, safeBottom: 20, safeRight: 0, keyboard: 0 };

describe("où se pose une feuille", () => {
  it("au pouce sur téléphone, sans jamais passer sous l'encoche", () => {
    const f = sheetFrame("auto", false, phone);
    expect(f).toMatchObject({ shape: "bottom", left: 8, right: 8, bottom: 8 });
    expect(f.maxHeight + 8).toBeLessThan(852 - 59);
  });
  it("au-dessus du clavier, elle se borne à la place qui reste", () => {
    const f = sheetFrame("auto", false, { ...phone, keyboard: 336 });
    expect(f.bottom).toBe(344);
    expect(f.maxHeight).toBeLessThanOrEqual(852 - 336 - 59 - 16);
  });
  it("une carte au centre sur tablette", () => {
    const f = sheetFrame("auto", true, pad);
    expect(f.shape).toBe("card");
    expect(f.left! * 2 + f.width!).toBe(1180);
  });
  it("au bord pendant un film ; téléphone debout, elle revient au pouce", () => {
    expect(sheetFrame("side", true, pad).shape).toBe("side");
    expect(sheetFrame("side", false, { ...phone, width: 852, height: 393 }).shape).toBe("side");
    expect(sheetFrame("side", false, phone).shape).toBe("bottom");
  });
  it("téléphone couché, va jusqu'au bord et laisse l'îlot à son contenu", () => {
    const f = sheetFrame("side", false, lying);
    expect(f).toMatchObject({ right: 10, width: 350 + 32, spare: 32 });
    expect(sheetFrame("side", true, pad)).toMatchObject({ right: 10, width: 400, spare: 0, top: 34 });
  });
  it("sort toujours entièrement de l'écran", () => {
    for (const [placement, isPad, room] of [["auto", false, phone], ["auto", true, pad], ["side", true, pad], ["side", false, lying]] as const) {
      const f = sheetFrame(placement, isPad, room);
      expect(sheetTravel(f, 400, room)).toBeGreaterThan(400);
    }
  });
});

describe("la lâcher", () => {
  it("se ferme sur l'élan ou passé les quatre dixièmes, sinon elle remonte", () => {
    expect(sheetCloses(10, 2000, 420)).toBe(true);
    expect(sheetCloses(200, 0, 420)).toBe(true);
    expect(sheetCloses(120, 0, 420)).toBe(false);
    expect(sheetCloses(200, -900, 420)).toBe(false);
  });
});
