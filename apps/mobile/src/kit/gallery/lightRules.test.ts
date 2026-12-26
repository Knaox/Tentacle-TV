import { describe, expect, it } from "vitest";
import { INK } from "../theme/inkFace";
import { mixColor, toCss } from "../theme/mix";
import { toNumber, type Palette, type PaletteRole } from "../theme/roles";
import { HARD_FACES } from "./hardFaces";
import { SAMPLE_FACES } from "./sampleFaces";

/**
 * LES RÈGLES DU CLAIR, tenues sur vingt-six peaux : huit thèmes, cinq films, douze images difficiles. Le calcul du
 * contraste (WCAG) vit ici, dans l'essai : l'app, elle, ne calcule aucune couleur.
 */
const FACES = [INK, ...SAMPLE_FACES, ...HARD_FACES];

const channel = (value: number) => (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
const luminance = (color: number) => [24, 16, 8].reduce((sum, shift, i) => sum + [0.2126, 0.7152, 0.0722][i] * channel(((color >>> shift) & 255) / 255), 0);
const contrast = (a: number, b: number) => {
  const [low, high] = [luminance(a), luminance(b)].sort((x, y) => x - y);
  return (high + 0.05) / (low + 0.05);
};
/** Une couleur translucide posée sur une autre. */
const over = (top: number, below: number) => mixColor(below, ((top & 0xffffff00) | 255) >>> 0, (top & 255) / 255);
const of = (palette: Palette, role: PaletteRole) => toNumber(palette[role]);

/** Le haut de la nappe (`PageBelow`) : `bg3` à 72 % sur la page. */
const lip = (light: Palette) => mixColor(of(light, "bg"), of(light, "bg3"), 0.72);

describe("le thème clair", () => {
  it.each(FACES.map((face) => [face.id, face] as const))("%s : chaque encre se lit sur chaque fond, du haut de la nappe au panneau", (_, face) => {
    const light = face.light!;
    const grounds = [of(light, "bg"), of(light, "bg1"), of(light, "bg2"), lip(light)];
    for (const ground of grounds) {
      expect(contrast(of(light, "ink"), ground), `encre sur ${toCss(ground)}`).toBeGreaterThanOrEqual(12);
      expect(contrast(of(light, "ink2"), ground), `encre seconde sur ${toCss(ground)}`).toBeGreaterThanOrEqual(7);
      for (const role of ["ink3", "key", "ok", "warn", "bad"] as const) expect(contrast(of(light, role), ground), `${role} sur ${toCss(ground)}`).toBeGreaterThanOrEqual(4.5);
    }
  });

  it.each(FACES.map((face) => [face.id, face] as const))("%s : le bas de la scène porte le texte blanc, et la page ne saute pas", (_, { dark, light }) => {
    const stage = of(light!, "stage");
    expect(contrast(0xffffffff, stage)).toBeGreaterThanOrEqual(12);
    expect(contrast(of(dark, "ink2"), stage)).toBeGreaterThanOrEqual(7);
    expect(contrast(of(dark, "ink3"), stage)).toBeGreaterThanOrEqual(4.5);
    // De la scène au bord de la nappe : moins de 11 fois plus clair. C'était 15 avec un bas de scène presque noir.
    expect(contrast(stage, lip(light!))).toBeLessThan(11);
  });

  it("aucun fond n'est blanc, aucune encre n'est noire", () => {
    for (const { light } of FACES) {
      for (const role of ["bg", "bg1", "bg2", "bg3"] as const) expect(luminance(of(light!, role))).toBeLessThan(0.89);
      expect(luminance(of(light!, "ink"))).toBeGreaterThan(0.004);
      expect(contrast(over(of(light!, "line"), of(light!, "bg")), of(light!, "bg"))).toBeGreaterThan(1.2);
    }
  });
});
