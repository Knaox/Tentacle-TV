import { beforeEach, describe, expect, it, vi } from "vitest";
import type { SheetCell } from "./stills";

let native: Record<string, ReturnType<typeof vi.fn>> | null = null;

vi.mock("expo", () => ({ requireOptionalNativeModule: () => native }));

beforeEach(() => {
  vi.resetModules();
  native = null;
});

const cell: SheetCell = { url: "https://jf/Videos/ab12/Trickplay/320/3.jpg?mediaSourceId=s&ApiKey=secret", columns: 10, rows: 10, col: 2, row: 7 };

describe("l'instant quitté", () => {
  it("porte un nom sans serveur ni jeton, le même par une autre adresse", async () => {
    const { stillName } = await import("./stills");
    expect(stillName(cell)).toBe("videos-ab12-trickplay-320-3_2-7-v2");
    expect(stillName({ ...cell, url: "http://t:1/api/jellyfin/Videos/AB12/Trickplay/320/3.jpg?token=x" })).toBe(stillName(cell));
    expect(stillName({ ...cell, col: 3 })).not.toBe(stillName(cell));
  });

  it("se découpe d'après sa planche et sa case", async () => {
    native = { knownStill: vi.fn(() => null), cutStill: vi.fn(async () => "file:///a.jpg") };
    const { cutStill, knownStill } = await import("./stills");
    expect(knownStill(cell)).toBeNull();
    expect(await cutStill(cell)).toBe("file:///a.jpg");
    expect(native.cutStill).toHaveBeenCalledWith(cell.url, "videos-ab12-trickplay-320-3_2-7-v2", [10, 10, 2, 7]);
  });

  it("manque sans lever : planche illisible, ou binaire d'avant", async () => {
    const { cutStill, knownStill } = await import("./stills");
    expect([knownStill(cell), await cutStill(cell)]).toEqual([null, null]);
    vi.resetModules();
    native = { readPixels: vi.fn() };
    const older = await import("./stills");
    expect([older.knownStill(cell), await older.cutStill(cell)]).toEqual([null, null]);
    vi.resetModules();
    native = { cutStill: vi.fn(async () => Promise.reject(new Error("coupé"))) };
    expect(await (await import("./stills")).cutStill(cell)).toBeNull();
  });
});
