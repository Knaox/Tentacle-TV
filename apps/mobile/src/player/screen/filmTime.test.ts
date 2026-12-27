import { describe, expect, it } from "vitest";
import { chapterAt, clockText, shareOf } from "./filmTime";

describe("les temps du lecteur", () => {
  it("se lisent comme une horloge", () => {
    expect(clockText(198.9)).toBe("3:18");
    expect(clockText(3828)).toBe("1:03:48");
    expect(clockText(-4)).toBe("0:00");
    expect(clockText(Number.NaN)).toBe("0:00");
  });

  it("ne sortent jamais de la barre", () => {
    expect(shareOf(30, 120)).toBe(0.25);
    expect(shareOf(200, 120)).toBe(1);
    expect(shareOf(10, 0)).toBe(0);
  });

  it("tombent dans le bon chapitre", () => {
    const chapters = [{ atSeconds: 0, rank: 1 }, { atSeconds: 60, rank: 2 }];
    expect(chapterAt(chapters, 59)?.rank).toBe(1);
    expect(chapterAt(chapters, 60)?.rank).toBe(2);
    expect(chapterAt([{ atSeconds: 5 }], 1)).toBeNull();
  });
});
