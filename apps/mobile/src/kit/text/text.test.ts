import { describe, expect, it } from "vitest";
import { frenchSpaces } from "./frenchSpaces";
import { titleLetters } from "./titleLetters";
import { cutOf, fitTitle, textWidth } from "./titleFit";

const phone = { width: 353, max: 104, min: 40, lines: 2 };

describe("la ponctuation française", () => {
  it("s'attache au mot qui la précède", () => {
    expect(frenchSpaces("Combien de temps avez-vous ?")).toBe("Combien de temps avez-vous\u00a0?");
    expect(frenchSpaces("« Mélanger » : 58 %")).toBe("«\u00a0Mélanger\u00a0»\u00a0: 58\u00a0%");
  });
  it("ne change rien à rejouer, ni ailleurs", () => {
    const once = frenchSpaces("Ça marche !");
    expect(frenchSpaces(once)).toBe(once);
    expect(frenchSpaces("12:30, Se7en?")).toBe("12:30, Se7en?");
  });
});

describe("le titre ajusté", () => {
  it("un mot court prend le plus grand corps, sur une ligne", () => {
    expect(fitTitle("Spring", phone)).toEqual({ size: 104, cut: "large", lines: ["Spring"] });
  });
  it("deux lignes quand elles permettent de grandir, équilibrées", () => {
    const { size, lines } = fitTitle("Tears of Steel", phone);
    expect(lines).toEqual(["Tears", "of Steel"]);
    expect(size).toBeGreaterThan(90);
  });
  it("chaque ligne tient dans la largeur, sans couper un mot", () => {
    for (const title of ["La Dame du vendredi", "Cosmos Laundromat", "La Nuit des morts-vivants", "Ça ira !", "Il était une fois dans l’Ouest"]) {
      const { size, cut, lines } = fitTitle(title, phone);
      expect(lines.join(" ")).toBe(frenchSpaces(title));
      for (const line of lines) expect(textWidth(line, cut) * size).toBeLessThanOrEqual(353);
    }
  });
  it("un emoji a sa place, ce qui le compose n'en a pas", () => {
    expect(textWidth("\ud83c\udfac", "large")).toBeGreaterThan(1.25);
    expect(textWidth("\ud842\udfb7", "large")).toBeLessThan(1.1);
    expect(textWidth("\u2764\ufe0f", "large")).toBe(textWidth("\u2764", "large"));
    expect(textWidth("\ud83d\udc4d\ud83c\udffd", "large")).toBe(textWidth("\ud83d\udc4d", "large"));
  });
  it("un titre interminable prend des lignes, pas une loupe", () => {
    const { size, lines } = fitTitle("Docteur Folamour ou : comment j’ai appris à ne plus m’en faire et à aimer la bombe", phone);
    expect(lines.length).toBeLessThanOrEqual(4);
    expect(size).toBeGreaterThanOrEqual(30);
  });
  it("un long mot rapetisse et reste entier ; un mot sans fin se coupe à un corps qui se lit", () => {
    const { size, lines, cut } = fitTitle("Donaudampfschifffahrtsgesellschaft", phone);
    expect(lines).toHaveLength(1);
    expect(textWidth(lines[0], cut) * size).toBeLessThanOrEqual(353);
    expect(fitTitle("Donau".repeat(16), phone)).toMatchObject({ size: 18, broken: true });
  });
  it("le japonais se compte en pleines largeurs", () => {
    const { size, cut } = fitTitle("千と千尋の神隠し", phone);
    expect(textWidth("千と千尋の神隠し", cut) * size).toBeLessThanOrEqual(353);
  });
  it("un titre vide ne casse rien", () => {
    expect(fitTitle("  ", phone)).toMatchObject({ lines: [""], size: 104 });
  });
  it("le dessin suit le corps", () => {
    expect([cutOf(28), cutOf(50), cutOf(90)]).toEqual(["text", "mid", "large"]);
  });
});

describe("une lettre que la police des titres n'a pas", () => {
  it("se décompose : la bonne police, et l'accent qu'elle sait poser", () => {
    expect(titleLetters("Rashōmon")).toBe("Rasho\u0304mon");
    expect(titleLetters("Šílený Łukasz")).toBe("Sílený Lukasz");
    expect(titleLetters("Phở")).toBe("Pho\u0309");
  });

  it("n'invente rien : le français tel quel, un autre alphabet au système", () => {
    expect(titleLetters("L’Été à Nîmes, Œuvre")).toBe("L’Été à Nîmes, Œuvre");
    expect(titleLetters("羅生門 Сталкер")).toBe("羅生門 Сталкер");
  });

  it("un accent posé ne prend pas de place", () => {
    expect(textWidth("Rasho\u0304mon", "text")).toBe(textWidth("Rashomon", "text"));
  });
});
