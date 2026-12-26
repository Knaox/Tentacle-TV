import { afterEach, describe, expect, it, vi } from "vitest";

/** Le module lu sur une plateforme, d'un côté ou de l'autre (`ui` : le fil d'interface). */
async function load(os: "ios" | "android", ui: boolean) {
  vi.resetModules();
  vi.doMock("react-native", () => ({ Platform: { OS: os } }));
  vi.doMock("react-native-reanimated", () => ({ processColor: (color: number) => `traitée ${color.toString(16)}` }));
  vi.stubGlobal("_WORKLET", ui);
  return import("./gradient");
}

const COLORS = [0x7c3aedff, 0xdb2777ff];

describe("un dégradé qui change de couleurs", () => {
  afterEach(() => { vi.unstubAllGlobals(); });

  it("iOS : la prop `colors`, écrite au premier rendu, traitée sur le fil d'interface", async () => {
    expect((await load("ios", false)).gradientOf(COLORS, [0, 1], 180)).toEqual({ colors: ["#7c3aedff", "#db2777ff"] });
    expect((await load("ios", true)).gradientOf(COLORS, [0, 1], 180)).toEqual({ colors: ["traitée 7c3aedff", "traitée db2777ff"] });
  });

  it("Android : le fond d'une vue, aux deux formes que React Native attend", async () => {
    expect((await load("android", false)).gradientOf(COLORS, [0, 0.665], 180)).toEqual({
      experimental_backgroundImage: [{
        type: "linear-gradient", direction: "180deg",
        colorStops: [{ color: "#7c3aedff", positions: ["0%"] }, { color: "#db2777ff", positions: ["66.5%"] }],
      }],
    });
    expect((await load("android", true)).gradientOf(COLORS, [0, 1], 100)).toEqual({
      experimental_backgroundImage: [{
        type: "linear-gradient", direction: { type: "angle", value: 100 },
        colorStops: [{ color: "traitée 7c3aedff", position: "0%" }, { color: "traitée db2777ff", position: "100%" }],
      }],
    });
  });
});
