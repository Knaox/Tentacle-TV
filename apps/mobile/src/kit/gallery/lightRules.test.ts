import { describe, expect, it } from "vitest";
import { glassInks } from "../components/glassInks";
import { GLASS_DOUBT, GLASS_RULE, GLASS_TALL, LIT_PILL, OFF, SOLID_COVER, coverOver } from "../components/measures";
import { INK } from "../theme/inkFace";
import { fade, mixColor, toCss } from "../theme/mix";
import { toNumber, type Palette, type PaletteRole } from "../theme/roles";
import { HARD_FACES } from "./hardFaces";
import { SAMPLE_FACES } from "./sampleFaces";

/**
 * LES RÈGLES DU CLAIR, tenues sur vingt-six peaux : huit thèmes, six films, douze images difficiles. Le calcul du
 * contraste (WCAG) vit ici, dans l'essai : l'app, elle, ne calcule aucune couleur.
 */
const FACES = [INK, ...SAMPLE_FACES, ...HARD_FACES];
/** Les peaux d'un film ; un thème choisi garde sa pleine voix. */
const FILM_FACES = [...SAMPLE_FACES.filter(({ id }) => ["spring", "sprite", "cosmos", "tos", "charge", "vertigo"].includes(id)), ...HARD_FACES];

const channel = (value: number) => (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
const luminance = (color: number) => [24, 16, 8].reduce((sum, shift, i) => sum + [0.2126, 0.7152, 0.0722][i] * channel(((color >>> shift) & 255) / 255), 0);
const contrast = (a: number, b: number) => {
  const [low, high] = [luminance(a), luminance(b)].sort((x, y) => x - y);
  return (high + 0.05) / (low + 0.05);
};
/** Une couleur translucide posée sur une autre. */
const over = (top: number, below: number) => mixColor(below, ((top & 0xffffff00) | 255) >>> 0, (top & 255) / 255);
/** La vivacité d'une couleur (le C d'OKLCH) : 0, un gris. */
function vivid(color: number): number {
  const [r, g, b] = [24, 16, 8].map((shift) => channel(((color >>> shift) & 255) / 255));
  const [l, m, s] = [0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b, 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b, 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b].map(Math.cbrt);
  return Math.hypot(1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s);
}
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

  it.each(FILM_FACES.map((face) => [face.id, face] as const))("%s : un film très vif ne fait pas un grand aplat vif", (_, { light }) => {
    // Sur une tablette, la page est un aplat de la moitié de l'écran : au-delà, un film brun la rendait pêche.
    expect(vivid(of(light!, "bg"))).toBeLessThanOrEqual(0.025);
    expect(vivid(lip(light!))).toBeLessThanOrEqual(0.034);
  });

  it.each(FILM_FACES.map((face) => [face.id, face] as const))("%s : le geste principal d'un film ne finit jamais en gris", (_, { dark, light }) => {
    for (const { action } of [dark, light!]) for (const stop of action) {
      expect(vivid(toNumber(stop)), stop).toBeGreaterThanOrEqual(0.075);
      expect(contrast(0xffffffff, toNumber(stop)), stop).toBeGreaterThanOrEqual(4.5);
    }
  });

  it.each(FACES.map((face) => [face.id, face] as const))("%s : éteint, un bouton se lit encore, sur la page, un panneau ou une image, en clair et en sombre", (_, { dark, light }) => {
    const places: [Palette, number][] = [
      [light!, of(light!, "bg")], [light!, of(light!, "bg1")], [light!, lip(light!)], [dark, of(dark, "bg")], [dark, of(dark, "bg1")], [dark, of(light!, "stage")],
    ];
    for (const [palette, ground] of places) {
      const faded = (color: number, alpha: number, below: number) => over(fade(color, alpha), below);
      // Le geste principal : son dégradé en lavis, son libellé à l'encre seconde.
      for (const stop of palette.action) expect(contrast(of(palette, "ink2"), faded(toNumber(stop), OFF.wash, ground)), `principal sur ${toCss(ground)}`).toBeGreaterThanOrEqual(4.5);
      // Un bouton courant, et le titre d'une ligne : l'encre, plus légère.
      const plain = faded(of(palette, "fill2"), OFF.fill, ground);
      expect(contrast(faded(of(palette, "ink"), OFF.text, plain), plain), `courant sur ${toCss(ground)}`).toBeGreaterThanOrEqual(4.5);
      expect(contrast(faded(of(palette, "ink"), OFF.text, ground), ground), `ligne sur ${toCss(ground)}`).toBeGreaterThanOrEqual(4.5);
      // Et il ne passe pas pour allumé : l'encre d'un bouton qui marche est au moins moitié plus contrastée.
      const working = over(of(palette, "fill2"), ground);
      expect(contrast(of(palette, "ink"), working) / contrast(faded(of(palette, "ink"), OFF.text, plain), plain)).toBeGreaterThan(1.5);
    }
  });

  it("éteint, le bouton blanc d'un lecteur se lit sur une image noire comme sur une image blanche", () => {
    for (const video of [0x000000ff, 0xffffffff]) {
      const button = over(fade(0xffffffff, OFF.white), video);
      expect(contrast(over(fade(0x141018ff, OFF.text), button), button)).toBeGreaterThanOrEqual(4.5);
    }
  });

  const parts = (color: number) => [(color >>> 24) & 255, (color >>> 16) & 255, (color >>> 8) & 255] as const;
  const LEVELS = [0, 51, 102, 153, 204, 255];
  const BACKDROPS = [
    ...Array.from({ length: 256 }, (_, v) => ((v << 24) | (v << 16) | (v << 8) | 255) >>> 0),
    ...LEVELS.flatMap((r) => LEVELS.flatMap((g) => LEVELS.map((b) => ((r << 24) | (g << 16) | (b << 8) | 255) >>> 0))),
  ];

  it.each(FACES.map((face) => [face.id, face] as const))("%s : sur un verre clair, un mot se lit quoi qu'il passe dessous", (_, { light }) => {
    const solid = of(light!, "glassSolid");
    expect(Math.abs((solid & 255) / 255 - SOLID_COVER)).toBeLessThan(0.005);
    // Le verre du système éclaircit un peu le noir : l'essai n'en tient pas compte, il reste une marge.
    const glass = (cover: number, below: number) => over(((solid & 0xffffff00) | Math.round(cover * 255)) >>> 0, below);
    for (const below of BACKDROPS) {
      const ground = glass(coverOver(parts(below)), below);
      const say = `sur ${toCss(below)}`;
      // Tout mot posé sur un verre : la barre, un champ, un avis, le mini-lecteur, l'année du ruban de couleurs.
      for (const role of Object.values(glassInks("light"))) expect(contrast(of(light!, role), ground), `${role} ${say}`).toBeGreaterThanOrEqual(4.5);
      // L'onglet allumé : son mot et son icône en couleur sont sur une pastille, un peu plus pleine que la barre.
      const pill = over(of(light!, "fill2"), glass(LIT_PILL, ground));
      expect(contrast(of(light!, "ink"), pill), `${say}, allumé`).toBeGreaterThanOrEqual(4.5);
      expect(contrast(of(light!, "key"), pill), `${say}, icône allumée`).toBeGreaterThanOrEqual(3);
    }
    for (const below of [0x000000ff, 0xffffffff]) {
      expect(contrast(of(light!, "ink"), over(of(light!, "fill2"), glass(GLASS_DOUBT, below)))).toBeGreaterThanOrEqual(4.5);
      // La colonne garde ses intertitres pâles.
      for (const role of ["ink", "ink2", "ink3"] as const) expect(contrast(of(light!, role), glass(GLASS_TALL, below))).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("le verre clair ne s'épaissit que sur du sombre", () => {
    const grey = (value: number) => coverOver([value, value, value]);
    for (let value = 1; value < 256; value++) expect(grey(value)).toBeLessThanOrEqual(grey(value - 1) + 0.01);
    expect(grey(150)).toBe(GLASS_RULE.floor);
    expect(grey(96)).toBeLessThan(0.42);
    expect(grey(0)).toBeLessThan(GLASS_DOUBT);
  });

  it("aucun fond n'est blanc, aucune encre n'est noire", () => {
    for (const { light } of FACES) {
      for (const role of ["bg", "bg1", "bg2", "bg3"] as const) expect(luminance(of(light!, role))).toBeLessThan(0.89);
      expect(luminance(of(light!, "ink"))).toBeGreaterThan(0.004);
      expect(contrast(over(of(light!, "line"), of(light!, "bg")), of(light!, "bg"))).toBeGreaterThan(1.2);
    }
  });
});
