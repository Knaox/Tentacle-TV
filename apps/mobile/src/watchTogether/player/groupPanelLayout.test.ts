import { describe, expect, it } from "vitest";
import { filmHeight, groupPanelLayout } from "./groupPanelLayout";

describe("le panneau du groupe pendant un film", () => {
  it("ne recouvre l'image que sur un téléphone couché", () => {
    expect(groupPanelLayout(393, 852, false)).toBe("below");
    expect(groupPanelLayout(852, 393, false)).toBe("over");
    expect(groupPanelLayout(1210, 834, true)).toBe("side");
    expect(groupPanelLayout(834, 1210, true)).toBe("below");
  });

  it("laisse au film son image entière, jamais plus de la moitié de l'écran", () => {
    expect(filmHeight(393, 852)).toBe(221);
    expect(filmHeight(834, 900)).toBe(450);
  });
});
