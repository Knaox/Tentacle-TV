import { describe, expect, it } from "vitest";
import { exitOf, stampOf, verdictOf } from "./throwing";

describe("le lâcher d'une carte", () => {
  it("un grand geste juge, un petit revient", () => {
    expect(verdictOf(174, 20, 0, 0)).toBe("like");
    expect(verdictOf(-174, 20, 0, 0)).toBe("dislike");
    expect(verdictOf(4, -240, 0, 0)).toBe("superlike");
    expect(verdictOf(4, 240, 0, 0)).toBe("skip");
    expect(verdictOf(60, 20, 0, 0)).toBeNull();
  });
  it("un geste vif juge avant la distance ; un geste qui revient ne juge pas", () => {
    expect(verdictOf(40, 0, 900, 0)).toBe("like");
    expect(verdictOf(180, 0, -900, 0)).toBeNull();
  });
  it("le mot suit le grand axe et la carte sort de son côté", () => {
    expect(stampOf("like", 94, 10)).toBe(1);
    expect(stampOf("superlike", 94, 10)).toBe(0);
    expect(stampOf("superlike", 10, -94)).toBe(1);
    expect(exitOf("dislike", 393, 852).x).toBeLessThan(-393);
  });
});
