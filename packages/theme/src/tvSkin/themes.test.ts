import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { contrastRatio, minContrastOnGradient } from "../utils/contrast";
import { BRAND_SKIN, GRAPHITE_SKIN, NEUTRAL_SKIN, skinColors, type Skin } from "./skin";
import {
  DEFAULT_THEME_CHOICE, FILM_MODES, parseThemeCode, READY_THEMES, readThemeChoice, readyThemeOf, themeCode, themeKey, THEME_FILM_KEY, THEME_SKIN_KEY,
  wornSkin,
} from "./themes";

const engine = (file: string) => readFileSync(new URL(`../../../../core/crates/tentacle-core/src/appearance/${file}`, import.meta.url), "utf8");
const ratio = (a: string, b: string) => contrastRatio(a, b) ?? 0;
const FILM: Skin = { hue: 208, chroma: 0.062, keyHue: 32, keyChroma: 0.165, keyLight: 0.72 };
const LAGOON = READY_THEMES[1].skin;

describe("les thèmes sont ceux du moteur (bureau, mobile)", () => {
  it("les huit, dans le même ordre, aux mêmes nombres", () => {
    const rust = engine("themes.rs");
    const found = [...rust.matchAll(/ready\("(\w+)", Skin::(?:BRAND|new\(([^)]+)\))\)/g)].map(([, id, numbers]) => [id, numbers?.split(",").map(Number)]);
    expect(found.map(([id]) => id)).toEqual(READY_THEMES.map((theme) => theme.id));
    for (const [i, [, numbers]] of found.entries()) {
      const { hue, chroma, keyHue, keyChroma, keyLight } = READY_THEMES[i].skin;
      if (numbers) expect([hue, chroma, keyHue, keyChroma, keyLight]).toEqual(numbers);
    }
    expect(engine("skin.rs")).toContain("BRAND: Self = Self::new(298.0, 0.068, 330.0, 0.15, 0.77)");
  });

  it("les mêmes clés, les mêmes valeurs gardées", () => {
    const rust = engine("choice.rs");
    expect(rust).toContain(`SKIN_KEY: &str = "${THEME_SKIN_KEY}"`);
    expect(rust).toContain(`FILM_KEY: &str = "${THEME_FILM_KEY}"`);
    for (const mode of FILM_MODES) expect(engine("look.rs")).toContain(`=> "${mode}"`);
    expect(themeKey(THEME_SKIN_KEY, "AB-12-cd")).toBe("tentacle_theme_skin:ab12cd");
  });
});

describe("le code d'un thème", () => {
  it("chaque thème prêt revient de son code, et se coche", () => {
    expect(themeCode(BRAND_SKIN)).toBe("mue-298-68-330-150-77");
    expect(parseThemeCode("  MUE-298-68-330-150-77 \n")).toBe(BRAND_SKIN);
    for (const theme of READY_THEMES) {
      expect(parseThemeCode(themeCode(theme.skin))).toBe(theme.skin);
      expect(readyThemeOf({ ...theme.skin })?.id).toBe(theme.id);
    }
    expect(readyThemeOf({ hue: 1, chroma: 0.01, keyHue: 2, keyChroma: 0.1, keyLight: 0.8 })).toBeUndefined();
  });

  it("refuse un code faux", () => {
    for (const wrong of [
      "", "mue-", "mue-298-68-330-150", "mue-298-68-330-150-77-1", "mue-360-68-330-150-77", "mue-298-101-330-150-77", "mue-298-68-330-201-77",
      "mue-298-68-330-150-40", "mue-298-68-330-+15-77", "mue-298-68-330-1.5-77", "encre-298-68-330-150-77", null,
    ]) expect(parseThemeCode(wrong), String(wrong)).toBeNull();
  });

  it("une valeur abîmée vaut « jamais réglée »", () => {
    expect(readThemeChoice(themeCode(LAGOON), "take")).toEqual({ theme: LAGOON, filmMode: "take" });
    for (const [skin, film] of [["mue-999", "autre"], [null, null], ["", ""]] as const) expect(readThemeChoice(skin, film)).toBe(DEFAULT_THEME_CHOICE);
  });
});

describe("ce que porte un lieu", () => {
  const worn = (asked: Skin, filmMode: "keep" | "blend" | "take", film?: Skin) => wornSkin(asked, { theme: LAGOON, filmMode }, film);

  it("le repère de la marque est le thème du profil, celui des pannes le même à demi-voix", () => {
    expect(worn(BRAND_SKIN, "blend")).toEqual({ skin: LAGOON, lead: LAGOON });
    expect(worn(NEUTRAL_SKIN, "blend").skin).toMatchObject({ hue: 214, chroma: 0.066 * 0.55, keyHue: 188 });
    expect(wornSkin(NEUTRAL_SKIN, DEFAULT_THEME_CHOICE).skin).toBe(NEUTRAL_SKIN);
  });

  it("garder : jamais le film ; mélanger : la page au film, le reste au thème ; prendre : tout au film", () => {
    expect(worn(FILM, "keep")).toEqual({ skin: LAGOON, lead: LAGOON });
    expect(worn(FILM, "blend")).toEqual({ skin: FILM, lead: LAGOON });
    expect(worn(FILM, "take")).toEqual({ skin: FILM, lead: FILM });
    expect(worn(BRAND_SKIN, "blend", FILM).skin).toBe(LAGOON);
    expect(worn(BRAND_SKIN, "take", FILM).skin).toBe(FILM);
  });

  it("une vidéo garde son graphite, quel que soit le choix", () => {
    for (const mode of FILM_MODES) expect(worn(GRAPHITE_SKIN, mode, FILM).skin).toBe(GRAPHITE_SKIN);
  });

  it("chaque thème reste lisible, seul ou sous un film", () => {
    for (const { skin: theme } of READY_THEMES) {
      for (const skin of [theme, FILM]) {
        const c = skinColors(skin, theme);
        expect(ratio(c.ink2, c.bg2)).toBeGreaterThan(7);
        expect(ratio(c.ink3, c.bg)).toBeGreaterThan(6);
        expect(ratio(c.key, c.bg)).toBeGreaterThan(4.5);
        expect(ratio(c.onKey, c.key)).toBeGreaterThan(4.5);
        c.playStops.slice(1).forEach((stop, i) => expect(minContrastOnGradient("#ffffff", c.playStops[i], stop)).toBeGreaterThan(3));
      }
    }
    expect(skinColors(BRAND_SKIN).brand).toEqual(["#7c3aed", "#db2777"]);
    expect(skinColors(FILM, LAGOON).play[0]).toBe(skinColors(LAGOON, LAGOON).brand[0]);
  });

  it("dessine le bouton de lecture comme un navigateur, même quand le thème sort du sRGB", () => {
    // « Lagon » sous un film orange, relevé au navigateur : parti de la couleur déjà rognée, le vert du milieu ternissait.
    const drawn = ["#00779d", "#008082", "#008460", "#008438", "#397f00", "#6c7700", "#8f6b00", "#a95e00", "#bb5000"];
    const channels = (hex: string) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
    const stops = skinColors({ hue: 236, chroma: 0.058, keyHue: 56, keyChroma: 0.17, keyLight: 0.78 }, LAGOON).playStops;
    stops.forEach((stop, i) => channels(stop).forEach((v, c) => expect(Math.abs(v - channels(drawn[i])[c])).toBeLessThanOrEqual(1)));
  });
});
