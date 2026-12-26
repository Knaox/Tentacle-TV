import { describe, expect, it } from "vitest";
import { faceOfLook, type LookColors } from "./fromLook";
import { INK } from "./inkFace";
import { fade, mixColor, mixTrack, toCss } from "./mix";
import { PALETTE_SIZE, ROLES, baseOf, pack, roleAt, toNumber } from "./roles";

describe("la peau, rangée et mêlée", () => {
  it("lit six et huit chiffres, et les réécrit", () => {
    expect(toNumber("#7c3aed")).toBe(0x7c3aedff);
    expect(toNumber("#ede7fd1f")).toBe(0xede7fd1f);
    expect(toCss(toNumber("#ede7fd1f"))).toBe("#ede7fd1f");
  });

  it("range le sombre puis le clair, chaque rôle à sa place, puis les cinq arrêts du dégradé", () => {
    const packed = pack(INK);
    expect(packed).toHaveLength(2 * PALETTE_SIZE);
    for (const role of ROLES) {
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

  it("un voile qui paraît garde sa teinte : jamais de gris en route", () => {
    expect(mixColor(0x00000000, 0xff0000ff, 0.5)).toBe(0xff000080);
  });

  it("une place entre deux palettes, et hors des bornes", () => {
    const track = [[0x000000ff], [0xffffffff], [0xff0000ff]];
    expect(mixTrack(track, 0.5)).toEqual([0x808080ff]);
    expect(mixTrack(track, -1)).toBe(track[0]);
    expect(mixTrack(track, 9)).toBe(track[2]);
  });

  it("allège sans toucher à la teinte", () => {
    expect(fade(0x12345680, 0.5)).toBe(0x12345640);
  });
});

describe("la réponse du moteur", () => {
  it("chaque rôle prend sa couleur, le dégradé et son encre aussi", () => {
    const colors = new Proxy({}, { get: (_, name) => (name === "action" ? { stops: ["#1", "#2", "#3", "#4", "#5"], ink: "#fff" } : `#${String(name)}`) }) as LookColors;
    const { dark } = faceOfLook("x", { dark: colors, light: colors });
    for (const role of ROLES) expect(dark[role], role).toMatch(/^#\w+/);
    expect([dark.bg, dark.key, dark.glassBar, dark.onAction]).toEqual(["#surface0", "#accent", "#glassBar", "#fff"]);
    expect(dark.action).toHaveLength(5);
  });
});
