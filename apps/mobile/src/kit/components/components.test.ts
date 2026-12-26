import { describe, expect, it } from "vitest";
import { layoutGrid, logoSize, snap } from "./measures";
import { ribbonUri } from "./ribbonImage";

const bytes = (uri: string) => [...Buffer.from(uri.split(",")[1], "base64")];
const u32 = (b: number[], at: number) => b[at] | (b[at + 1] << 8) | (b[at + 2] << 16) | (b[at + 3] << 24);

describe("le ruban en image", () => {
  it("couché : une ligne, dans l'ordre, complétée à quatre octets", () => {
    const b = bytes(ribbonUri(["#ff0000", "#00ff00", "#0000ff"])!);
    expect([u32(b, 18), u32(b, 22), u32(b, 2)]).toEqual([3, 1, b.length]);
    expect(b.slice(54)).toEqual([0, 0, 255, 0, 255, 0, 255, 0, 0, 0, 0, 0]);
  });
  it("debout : la première couleur est en haut", () => {
    const b = bytes(ribbonUri(["#ff0000", "#0000ff"], true)!);
    expect([u32(b, 18), u32(b, 22)]).toEqual([1, 2]);
    expect(b.slice(54)).toEqual([255, 0, 0, 0, 0, 0, 255, 0]);
  });
  it("rien, ou une couleur illisible, ne casse rien", () => {
    expect(ribbonUri([])).toBeNull();
    expect(bytes(ribbonUri(["bleu"])!).slice(54, 57)).toEqual([0, 0, 0]);
  });
});

describe("le partage d'une grille", () => {
  it("trois colonnes au téléphone, sans jamais dépasser la largeur", () => {
    for (const width of [320, 335, 353, 390, 400]) {
      const { columns, cell, gap } = layoutGrid(width, false);
      expect(columns).toBe(3);
      expect(cell * 3 + gap * 2).toBeLessThanOrEqual(width);
      expect(cell * 3 + gap * 2).toBeGreaterThan(width - 0.1);
    }
  });
  it("sur tablette, autant qu'il en tient à 124 points", () => {
    const { columns, cell } = layoutGrid(850, true);
    expect(columns).toBe(6);
    expect(cell).toBeGreaterThanOrEqual(124);
  });
  it("une place trop étroite ne rend pas une largeur négative", () => {
    expect(layoutGrid(0, false).cell).toBe(0);
  });
});

describe("le curseur et le logo", () => {
  it("s'arrête sur un pas, et sur ses bornes", () => {
    expect([snap(102, 5, 230, 5), snap(-4, 5, 230, 5), snap(999, 5, 228, 5), snap(0.42, 0, 1, 0)]).toEqual([100, 5, 228, 0.42]);
  });
  it("un logo garde ses proportions, large ou haut", () => {
    expect(logoSize({ width: 800, height: 200 }, { width: 300, height: 118 })).toEqual({ width: 300, height: 75 });
    expect(logoSize({ width: 200, height: 400 }, { width: 300, height: 118 })).toEqual({ width: 59, height: 118 });
    expect(logoSize({ width: 0, height: 10 }, { width: 300, height: 118 })).toBeNull();
  });
});
