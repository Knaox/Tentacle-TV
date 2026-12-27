import { describe, expect, it } from "vitest";
import { BAR, barBottom, barFootprint, foldedTabBox, isPassing, miniBox, pillBox, restingAt, searchBox, tabBoxes } from "./barGeometry";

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

describe("la barre qui revient d'en bas", () => {
  const tabs = tabBoxes([38, 50, 72, 30], pillBox("full", W).w);
  const middle = BAR.height / 2;

  it("dès qu'elle se touche telle qu'on la voit, le mini-lecteur ne couvre plus aucun onglet", () => {
    const mini = miniBox("full", W);
    for (let offset = 0; offset <= 200; offset++) {
      const covers = mini.y + offset + mini.h > 0;
      if (covers) expect(isPassing(offset)).toBe(true);
    }
    expect(isPassing(0)).toBe(false);
  });
  it("le doigt prend l'onglet qui sera là, jamais ce qui passe", () => {
    tabs.forEach((box, index) => expect(restingAt(box.x + box.w / 2, middle, "full", W, tabs, 0)).toBe(index));
    expect(restingAt(W - middle, middle, "full", W, tabs, 0)).toBe("search");
  });
  it("les bords de la pilule sont à ses onglets, l'intervalle avant la loupe à personne", () => {
    expect(restingAt(1, middle, "full", W, tabs, 2)).toBe(0);
    expect(restingAt(pillBox("full", W).w - 1, middle, "full", W, tabs, 0)).toBe(tabs.length - 1);
    expect(restingAt(pillBox("full", W).w + BAR.gap / 2, middle, "full", W, tabs, 0)).toBeNull();
  });
  it("repliée, seul l'onglet où l'on est ; en recherche, le champ se prend lui-même", () => {
    expect(restingAt(middle, middle, "folded", W, tabs, 2)).toBe(2);
    expect(restingAt(W / 2, middle, "folded", W, tabs, 2)).toBeNull();
    expect(restingAt(W / 2, middle, "search", W, tabs, 1)).toBeNull();
  });
});
