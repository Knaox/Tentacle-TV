import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { contrastRatio } from "../utils/contrast";
import { skinOfSamples } from "./artwork";
import { BRAND_SKIN, skinColors } from "./skin";

type Rgb = [number, number, number];
const FOREST: Rgb[] = [[34, 70, 44], [28, 60, 40], [40, 82, 50], [200, 96, 40]];

describe("la peau d'une œuvre", () => {
  it("prend l'ambiance pour le fond, la couleur la plus franche pour la couleur vive", () => {
    const skin = skinOfSamples(FOREST);
    expect(skin.hue).toBeGreaterThan(60);
    expect(skin.hue).toBeLessThan(160);
    expect(skin.keyHue).toBeGreaterThan(30);
    expect(skin.keyHue).toBeLessThan(70);
  });

  it("laisse la couleur vive à la marque sur une image en noir et blanc", () => {
    const skin = skinOfSamples([[20, 20, 20], [120, 120, 121], [220, 220, 220]]);
    expect(skin.keyHue).toBe(BRAND_SKIN.keyHue);
    expect(skin.chroma).toBeLessThan(0.02);
  });

  it("rend la marque sans image", () => {
    expect(skinOfSamples([])).toBe(BRAND_SKIN);
  });

  it("garde le texte lisible, même sur une image d'une seule couleur saturée", () => {
    for (const rgb of [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0], [0, 255, 255], [255, 0, 255]] as Rgb[]) {
      const c = skinColors(skinOfSamples([rgb, rgb]));
      expect(contrastRatio(c.ink3, c.bg1)).toBeGreaterThan(4.5);
      expect(contrastRatio(c.key, c.bg)).toBeGreaterThan(4.5);
      expect(contrastRatio(c.onKey, c.key)).toBeGreaterThan(4.5);
    }
  });
});

/** Les titres ajustés de la TV sont ceux du mobile : mêmes polices, mêmes largeurs, mêmes règles. */
describe("les titres en condensée", () => {
  const apps = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../apps");
  it.each(["titleFit.ts", "titleLetters.ts", "titleMetrics.generated.ts", "frenchSpaces.ts"])("%s : la TV recopie le mobile à l'octet près", (file) => {
    expect(readFileSync(resolve(apps, "tv/src/redesign/text", file), "utf8")).toBe(readFileSync(resolve(apps, "mobile/src/kit/text", file), "utf8"));
  });
});
