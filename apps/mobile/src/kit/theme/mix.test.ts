import { describe, expect, it } from "vitest";
import { faceOfLook, type LookColors } from "./fromLook";
import { INK } from "./inkFace";
import { colorNow, fade, mixColor, mixTrack, toCss } from "./mix";
import { PALETTE_SIZE, ROLES, baseOf, pack, roleAt, strengthen, toNumber } from "./roles";

describe("la peau, rangée et mêlée", () => {
  it("le haut de la nappe : le ton du film en clair, la page en sombre", () => {
    const packed = pack(INK);
    expect(packed[baseOf("light") + roleAt("lip")]).toBe(toNumber(INK.light!.bg3));
    expect(packed[baseOf("dark") + roleAt("lip")]).toBe(toNumber(INK.dark.bg));
  });

  it("lit six et huit chiffres, et les réécrit", () => {
    expect(toNumber("#7c3aed")).toBe(0x7c3aedff);
    expect(toNumber("#ede7fd1f")).toBe(0xede7fd1f);
    expect(toCss(toNumber("#ede7fd1f"))).toBe("#ede7fd1f");
  });

  it("range le sombre puis le clair, chaque rôle à sa place, puis les cinq arrêts du dégradé", () => {
    const packed = pack(INK);
    expect(packed).toHaveLength(2 * PALETTE_SIZE);
    for (const role of ROLES) {
      if (role === "lip") continue;
      expect(packed[baseOf("dark") + roleAt(role)]).toBe(toNumber(INK.dark[role]));
      expect(packed[baseOf("light") + roleAt(role)]).toBe(toNumber(INK.light![role]));
    }
    expect(packed.slice(-5)).toEqual(INK.light!.action.map(toNumber));
  });

  it("une peau sans clair reste sombre", () => {
    const packed = pack({ ...INK, light: undefined });
    expect(packed.slice(PALETTE_SIZE)).toEqual(packed.slice(0, PALETTE_SIZE));
  });

  it("mêle au milieu, et rend les bouts tels quels", () => {
    expect(mixColor(0x000000ff, 0xffffffff, 0.5)).toBe(0x808080ff);
    expect(mixColor(0x123456ff, 0xffffffff, 0)).toBe(0x123456ff);
    expect(mixColor(0x123456ff, 0xffffff80, 1)).toBe(0xffffff80);
  });

  it("entre deux couleurs voisines, ne rend que les pas qui se voient ; entre deux couleurs lointaines, le chemin entier", () => {
    const shades = (a: number, b: number) => new Set(Array.from({ length: 34 }, (_, i) => mixColor(a, b, i / 33)));
    // Un blanc cassé vers un autre : sept crans d'écart, quatre couleurs au lieu d'une par image.
    expect(shades(0xf5f3faff, 0xfbf1f3ff).size).toBe(4);
    expect(shades(0x101018ff, 0xf0e0ffff).size).toBeGreaterThan(30);
    // Jamais plus loin de la couleur juste que ce que l'œil distingue.
    for (let i = 0; i <= 33; i++) {
      const exact = 0x10 + (0x40 - 0x10) * (i / 33);
      expect(Math.abs((mixColor(0x101010ff, 0x404040ff, i / 33) >>> 24) - exact)).toBeLessThanOrEqual(2);
    }
  });

  it("un voile qui paraît garde sa teinte : jamais de gris en route", () => {
    expect(mixColor(0x00000000, 0xff0000ff, 0.5)).toBe(0xff000080);
  });

  it("une place entre deux palettes, et hors des bornes", () => {
    const track = [[0x000000ff], [0xffffffff], [0xff0000ff]];
    expect(mixTrack(track, 0.5)).toEqual([0x808080ff]);
    expect(mixTrack(track, -1)).toBe(track[0]);
    expect(mixTrack(track, 9)).toBe(track[2]);
  });

  it("du sombre au clair : part de l'un, arrive à l'autre, et rebrousse chemin sans sauter", () => {
    const now = [0x000000ff, 0xffffffff];
    expect([0, 0.5, 1].map((turn) => colorNow(now, 1, 0, turn, 0))).toEqual([0x000000ff, 0x808080ff, 0xffffffff]);
    // Changer d'avis à 30 % : les deux bouts s'échangent, et l'on est à 70 % du retour, à la même couleur.
    expect(colorNow(now, 0, 1, 0.7, 0)).toBe(colorNow(now, 1, 0, 0.3, 0));
  });

  it("allège sans toucher à la teinte", () => {
    expect(fade(0x12345680, 0.5)).toBe(0x12345640);
  });
});

describe("le contraste augmenté", () => {
  it("chaque encre prend celle d'au-dessus, le verre devient plein, et rien d'autre ne bouge", () => {
    const more = strengthen(INK.light!);
    expect([more.ink, more.ink2, more.ink3]).toEqual([INK.light!.ink, INK.light!.ink, INK.light!.ink2]);
    expect([more.glass, more.glassBar]).toEqual([INK.light!.glassSolid, INK.light!.glassSolid]);
    expect([more.bg, more.key, more.stage]).toEqual([INK.light!.bg, INK.light!.key, INK.light!.stage]);
    expect(pack(INK, true)).not.toEqual(pack(INK));
    expect(pack(INK, false)).toEqual(pack(INK));
  });
});

describe("la réponse du moteur", () => {
  it("chaque rôle prend sa couleur, le dégradé et son encre aussi", () => {
    const colors = new Proxy({}, { get: (_, name) => (name === "action" ? { stops: ["#1", "#2", "#3", "#4", "#5"], ink: "#fff" } : `#${String(name)}`) }) as LookColors;
    const { dark } = faceOfLook("x", { dark: colors, light: colors });
    for (const role of ROLES) if (role !== "lip") expect(dark[role], role).toMatch(/^#\w+/);
    expect([dark.bg, dark.key, dark.glassBar, dark.onAction]).toEqual(["#surface0", "#accent", "#glassBar", "#fff"]);
    expect(dark.action).toHaveLength(5);
  });
});
