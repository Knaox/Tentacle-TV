import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("react-native-reanimated", () => ({ processColor: (color: number) => `traitée ${color.toString(16)}` }));

const COLORS = [0x7c3aedff, 0xdb2777ff];

describe("un dégradé qui change de couleurs", () => {
  afterEach(() => { vi.unstubAllGlobals(); });

  it("le fond d'une vue, aux deux formes que React Native attend : écrit au premier rendu, traité sur le fil d'interface", async () => {
    const { gradientOf } = await import("./gradient");
    vi.stubGlobal("_WORKLET", false);
    expect(gradientOf(COLORS, [0, 0.665], 180)).toEqual({
      experimental_backgroundImage: [{
        type: "linear-gradient", direction: "180deg",
        colorStops: [{ color: "#7c3aedff", positions: ["0%"] }, { color: "#db2777ff", positions: ["66.5%"] }],
      }],
    });
    vi.stubGlobal("_WORKLET", true);
    expect(gradientOf(COLORS, [0, 1], 100)).toEqual({
      experimental_backgroundImage: [{
        type: "linear-gradient", direction: { type: "angle", value: 100 },
        colorStops: [{ color: "traitée 7c3aedff", position: "0%" }, { color: "traitée db2777ff", position: "100%" }],
      }],
    });
  });
});
