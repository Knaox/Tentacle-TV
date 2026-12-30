import { describe, expect, it } from "vitest";
import { contrastRatio, minContrastOnGradient } from "../utils/contrast";
import { oklch, oklchRamp, toOklch } from "./oklch";
import { alpha, BRAND_SKIN, FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE, GRAPHITE_SKIN, NEUTRAL_SKIN, skinColors, type Skin } from "./skin";

const ratio = (a: string, b: string) => contrastRatio(a, b) ?? 0;

/** Toutes les peaux qu'un titre peut donner : chaque teinte, aux bornes de `skinOfArtwork`. */
function* everySkin(): Generator<Skin> {
  for (let hue = 0; hue < 360; hue += 30) {
    for (let keyHue = 0; keyHue < 360; keyHue += 30) {
      for (const chroma of [0, 0.09]) {
        for (const keyLight of [0.7, 0.88]) yield { hue, chroma, keyHue, keyChroma: 0.19, keyLight };
      }
    }
  }
}

describe("oklch en hexadécimal", () => {
  it("rend les couleurs connues", () => {
    expect(oklch(1, 0, 0)).toBe("#ffffff");
    expect(oklch(0, 0, 0)).toBe("#000000");
    // Le rouge, le vert et le bleu du sRGB (CSS Color 4).
    expect(oklch(0.627955, 0.257683, 29.2339)).toBe("#ff0000");
    expect(oklch(0.86644, 0.294827, 142.4953)).toBe("#00ff00");
    expect(oklch(0.452014, 0.313214, 264.052)).toBe("#0000ff");
  });

  it("revient à ses trois nombres", () => {
    const back = toOklch(oklch(0.6, 0.1, 280));
    expect(back.l).toBeCloseTo(0.6, 2);
    expect(back.c).toBeCloseTo(0.1, 2);
    expect(back.h).toBeCloseTo(280, 0);
  });

  it("prend le plus court chemin entre deux teintes", () => {
    const middle = toOklch(oklchRamp({ l: 0.6, c: 0.1, h: 350 }, { l: 0.6, c: 0.1, h: 30 }, 3)[1]);
    expect(Math.min(middle.h, 360 - middle.h)).toBeLessThan(12);
  });
});

describe("la peau", () => {
  it("rend le même objet pour la même peau", () => {
    expect(skinColors({ ...BRAND_SKIN })).toBe(skinColors(BRAND_SKIN));
  });

  it("dessine le bouton de lecture comme l'artefact : le rose ne ternit pas entre le violet et l'orange", () => {
    // Relevé sur la planche de la page de fin (Caminandes), dessinée par un navigateur.
    const drawn = ["#7c3aed", "#9730d6", "#ab28b9", "#bb229a", "#c52079", "#ca2658", "#ca3234", "#c54100", "#bb5100"];
    expect(skinColors({ hue: 236, chroma: 0.058, keyHue: 56, keyChroma: 0.17, keyLight: 0.78 }).playStops).toEqual(drawn);
  });

  it("l'aplat d'un volet qui glisse : la page sous son voile, à la teinte de la peau", () => {
    expect(skinColors(BRAND_SKIN).shaded).toBe("#0b0714");
    expect(skinColors({ ...BRAND_SKIN, hue: 152 }).shaded).not.toBe("#0b0714");
  });

  it("garde un fond sombre et une encre presque blanche", () => {
    for (const skin of [BRAND_SKIN, NEUTRAL_SKIN, GRAPHITE_SKIN]) {
      const c = skinColors(skin);
      expect(ratio(c.ink, c.bg)).toBeGreaterThan(14);
      expect(c.play[0]).toBe("#7c3aed");
    }
  });

  it("garde le contraste du texte, quel que soit le film", () => {
    for (const skin of everySkin()) {
      const c = skinColors(skin);
      expect(ratio(c.ink, c.bg2)).toBeGreaterThan(10);
      expect(ratio(c.ink2, c.bg2)).toBeGreaterThan(7);
      expect(ratio(c.ink3, c.bg)).toBeGreaterThan(6);
      expect(ratio(c.ink3, c.bg1)).toBeGreaterThan(4.5);
      expect(ratio(c.key, c.bg)).toBeGreaterThan(4.5);
      expect(ratio(c.onKey, c.key)).toBeGreaterThan(4.5);
      // Le libellé blanc et gras de « Lire » : un grand texte.
      c.playStops.slice(1).forEach((stop, i) => expect(minContrastOnGradient("#ffffff", c.playStops[i], stop)).toBeGreaterThan(3));
    }
  });

  it("se lit sur le blanc du focus", () => {
    expect(ratio(FOCUS_INK, FOCUS_WHITE)).toBeGreaterThan(15);
    expect(ratio(FOCUS_INK_SOFT, FOCUS_WHITE)).toBeGreaterThan(7);
  });

  it("change l'opacité d'une couleur, quelle que soit son écriture", () => {
    expect(alpha("#102030", 0.5)).toBe("rgba(16, 32, 48, 0.5)");
    expect(alpha("rgba(16, 32, 48, 0.1)", 0.5)).toBe("rgba(16, 32, 48, 0.5)");
    expect(alpha("transparent", 0.5)).toBe("transparent");
  });
});
