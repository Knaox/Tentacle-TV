import { describe, expect, it } from "vitest";
import { BAR, barBottom, barFootprint, fitTabs, foldedTabBox, isPassing, middleOf, miniBox, pillBox, restingAt, searchBox, tabUnder, widthAt, WORD } from "./barGeometry";

const W = 393 - 2 * BAR.side;
const tabBoxes = (widths: number[], pill: number) => fitTabs(widths.map((width) => ({ width })), pill).boxes;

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
  it("repliée, l'onglet est au centre de son rond", () => {
    const box = foldedTabBox();
    expect(box.x + box.w / 2).toBe(BAR.height / 2);
  });
  it("reste au-dessus de l'indicateur d'accueil ; sans lui, à 14 points du bord", () => {
    expect(barBottom(34)).toBe(22);
    expect(barBottom(0)).toBe(14);
    // Android : le trait du système (24) ne touche pas la barre ; ses trois boutons (48) restent entiers dessous.
    expect(barBottom(24)).toBe(18);
    expect(barBottom(48)).toBeGreaterThan(48);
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

describe("les mots de la barre", () => {
  // Mesurés dans l'app, en Figtree au corps de base.
  const FRENCH = [{ width: 41 }, { width: 53 }, { width: 69 }, { width: 55, borrowed: true }, { width: 21 }];
  const ENGLISH = [{ width: 33 }, { width: 39 }, { width: 39 }, { width: 51, borrowed: true }, { width: 17 }];
  const LONG = FRENCH.map((word) => (word.borrowed ? { ...word, width: 150 } : word));
  const pillOf = (screen: number) => pillBox("full", screen - 2 * BAR.side).w;

  it("tiennent dans leur onglet, sans toucher celui d'à côté : tous les écrans, toutes les langues, tous les textes agrandis", () => {
    for (const screen of [320, 360, 375, 393, 402, 430, 440]) for (const words of [FRENCH, ENGLISH, LONG, FRENCH.slice(0, 3), LONG.slice(1)]) for (const scale of [0.85, 1, 1.35, 2.4]) {
      const fit = fitTabs(words, pillOf(screen), scale);
      fit.boxes.forEach((box, i) => {
        expect(box.w - fit.words[i]).toBeGreaterThanOrEqual(7.9);
        expect(box.w).toBeGreaterThanOrEqual(screen > 320 ? 43.9 : 42);
        if (i > 0) expect(box.x).toBeCloseTo(fit.boxes[i - 1].x + fit.boxes[i - 1].w);
      });
      const last = fit.boxes.at(-1)!;
      expect(last.x + last.w).toBeCloseTo(pillOf(screen) - BAR.inset, 5);
      expect(fit.size).toBeGreaterThanOrEqual(WORD.min);
    }
  });
  it("cinq onglets sur 375 points : ils rapetissent ensemble, aucun ne se coupe", () => {
    const fit = fitTabs(FRENCH, pillOf(375));
    expect(fit.size).toBeLessThan(WORD.base);
    fit.words.forEach((width, i) => expect(width).toBeGreaterThanOrEqual((FRENCH[i].width * fit.size) / WORD.base - 0.01));
  });
  it("un nom d'extension très long se coupe, pas les nôtres", () => {
    const fit = fitTabs(LONG, pillOf(375));
    LONG.forEach((word, i) => {
      const whole = (word.width * fit.size) / WORD.base;
      if (word.borrowed) expect(fit.words[i]).toBeLessThan(whole);
      else expect(fit.words[i]).toBeGreaterThanOrEqual(whole - 0.01);
    });
  });
  it("« Moi » n'a plus la bulle la plus étroite : la place qui reste va aux petits mots d'abord", () => {
    const { boxes } = fitTabs(FRENCH, pillOf(440));
    expect(boxes[4].w).toBeGreaterThan(56);
    const short = boxes.filter((_, i) => FRENCH[i].width < 50).map(({ w }) => w);
    expect(Math.max(...short) - Math.min(...short)).toBeLessThan(0.1);
  });
  it("de la place : le corps de la maquette, ou le texte agrandi de l'utilisateur", () => {
    expect(fitTabs(FRENCH.slice(0, 3), pillOf(393)).size).toBe(WORD.base);
    expect(fitTabs(FRENCH.slice(0, 3), pillOf(430), 1.35).size).toBeGreaterThan(WORD.base);
  });
});

describe("la barre qu'on glisse", () => {
  const tabs = tabBoxes([41, 53, 69, 55, 21], pillBox("full", 440 - 2 * BAR.side).w);
  it("le doigt trouve toujours un onglet, même sorti de la pilule", () => {
    tabs.forEach((box, i) => expect(tabUnder(box.x + box.w / 2, tabs)).toBe(i));
    expect(tabUnder(-80, tabs)).toBe(0);
    expect(tabUnder(900, tabs)).toBe(4);
  });
  it("la bulle a la largeur de l'onglet qu'elle couvre, et passe de l'une à l'autre sans saut", () => {
    tabs.forEach((box, i) => expect(widthAt(middleOf(tabs, i), tabs)).toBeCloseTo(box.w));
    let last = widthAt(middleOf(tabs, 0), tabs);
    for (let x = middleOf(tabs, 0); x <= middleOf(tabs, 4); x += 1) {
      const now = widthAt(x, tabs);
      expect(Math.abs(now - last)).toBeLessThan(1);
      last = now;
    }
  });
});
