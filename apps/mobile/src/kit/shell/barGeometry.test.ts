import { describe, expect, it } from "vitest";
import { BAR, barBottom, barFootprint, foldedTabBox, miniBox, pillBox, searchBox, tabBoxes } from "./barGeometry";

const W = 393 - 2 * BAR.side;

describe("la barre du bas", () => {
  it("la pilule et la loupe ne se touchent jamais, dans aucun état", () => {
    for (const state of ["full", "folded", "search"] as const) {
      const pill = pillBox(state, W);
      const search = searchBox(state, W);
      expect(pill.x + pill.w + BAR.gap).toBeLessThanOrEqual(search.x);
      expect(search.x + search.w).toBe(W);
    }
  });
  it("la loupe devient champ : elle prend la place des onglets", () => {
    expect(searchBox("search", W).w).toBe(pillBox("full", W).w);
    expect(pillBox("search", W).w).toBe(BAR.height);
  });
  it("le mini-lecteur est au-dessus de la barre, puis entre l'onglet et la loupe quand elle se replie", () => {
    const above = miniBox("full", W);
    expect(above.y + above.h).toBeLessThanOrEqual(-8);
    const between = miniBox("folded", W);
    expect(between.x).toBeGreaterThanOrEqual(pillBox("folded", W).w);
    expect(between.x + between.w).toBeLessThanOrEqual(searchBox("folded", W).x);
    expect(between.y).toBe(0);
  });
  it("les onglets remplissent la pilule, à la largeur de leur mot", () => {
    const boxes = tabBoxes([38, 50, 72, 30, 22], pillBox("full", W).w);
    const last = boxes.at(-1)!;
    expect(last.x + last.w).toBeCloseTo(pillBox("full", W).w - BAR.inset);
    expect(boxes[2].w).toBeGreaterThan(boxes[4].w);
  });
  it("sur 320 points, cinq mots longs se resserrent sans passer sous la cible du doigt", () => {
    const pill = pillBox("full", 320 - 2 * BAR.side).w;
    const boxes = tabBoxes([60, 70, 90, 80, 40], pill);
    expect(Math.min(...boxes.map((b) => b.w))).toBeGreaterThanOrEqual(40);
    expect(boxes.at(-1)!.x + boxes.at(-1)!.w).toBeLessThanOrEqual(pill);
  });
  it("quatre onglets (connexion directe) ou deux (hors ligne) tiennent de la même façon", () => {
    expect(tabBoxes([38, 50, 72, 22], 293)).toHaveLength(4);
    expect(tabBoxes([80, 22], 293).at(-1)!.x + tabBoxes([80, 22], 293).at(-1)!.w).toBeCloseTo(289);
  });
  it("repliée, l'onglet est au centre de son rond", () => {
    const box = foldedTabBox();
    expect(box.x + box.w / 2).toBe(BAR.height / 2);
  });
  it("reste au-dessus de l'indicateur d'accueil ; sans lui, à 14 points du bord", () => {
    expect(barBottom(34)).toBe(22);
    expect(barBottom(0)).toBe(14);
    expect(barFootprint(34, true) - barFootprint(34, false)).toBe(BAR.miniRise);
  });
});
