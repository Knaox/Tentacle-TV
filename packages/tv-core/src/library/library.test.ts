import { describe, expect, it } from "vitest";
import { rainbowOrder, toneOf, type Rgb, type Tone } from "./colorTone";
import { EVENING_MOST, eveningAfter, eveningBefore, eveningOf, moviesMinutes } from "./evening";
import { BEFORE_ID, isManyChoice, libraryGroupShown, pickSort, yearChoices } from "./libraryChoices";
import { deckOf, drawFrom, drawingStatus } from "./randomPick";
import { SPECTRUM, spectrumBarOf, spectrumBars, spectrumTitleOf } from "./spectrum";

const many = (count: number, rgb: Rgb): Rgb[] => Array.from({ length: count }, () => rgb);
const tone = (hue: number | null, light = 0.5): Tone => ({ hue, light });

describe("le ton d'une affiche (règle du moteur, `tone.rs`)", () => {
  it("la couleur qui tient la place l'emporte sur un coin vif", () => {
    const hue = toneOf([...many(2, [20, 70, 230]), ...many(14, [226, 88, 34])])?.hue ?? -1;
    expect(hue).toBeGreaterThan(25);
    expect(hue).toBeLessThan(60);
  });

  it("une affiche grise n'a pas de teinte, même sous un tampon rouge", () => {
    const greys = Array.from({ length: 253 }, (_, i): Rgb => [i % 200, i % 200, i % 200]);
    expect(toneOf([...many(3, [200, 30, 30]), ...greys])?.hue).toBeNull();
  });

  it("sans empreinte, rien", () => {
    expect(toneOf([])).toBeNull();
  });
});

describe("l'arc-en-ciel (règle du moteur, `arrange.rs`)", () => {
  it("les colorées le long des teintes, les grises de la claire à la sombre, puis l'inconnu", () => {
    const all = [null, tone(null, 0.1), tone(5), tone(250), tone(null, 0.9), tone(28)];
    expect(rainbowOrder(all)).toEqual([5, 3, 2, 4, 1, 0]);
  });

  it("à ton égal, l'ordre reçu", () => {
    expect(rainbowOrder([null, tone(250), tone(28), tone(250)])).toEqual([2, 1, 3, 0]);
  });
});

describe("le spectre", () => {
  it("une barre par titre tant qu'elles se voient, puis une pour plusieurs", () => {
    expect(spectrumBars(19)).toBe(19);
    expect(spectrumBars(4)).toBe(0);
    const bars = spectrumBars(1200);
    expect(bars * SPECTRUM.narrowest + (bars - 1) * SPECTRUM.gap).toBeLessThanOrEqual(SPECTRUM.width);
    expect(bars).toBe(166);
  });

  it("chaque titre a sa barre, la première au premier, la dernière au dernier", () => {
    expect([0, 7, 18].map((i) => spectrumBarOf(i, 19, 19))).toEqual([0, 7, 18]);
    expect([0, 1199].map((i) => spectrumBarOf(i, 1200, 166))).toEqual([0, 165]);
    expect(spectrumBarOf(0, 0, 0)).toBe(-1);
  });

  it("une barre prend la couleur d'un titre qu'elle couvre", () => {
    for (let bar = 0; bar < 166; bar++) expect(spectrumBarOf(spectrumTitleOf(bar, 1200, 166), 1200, 166)).toBe(bar);
    expect(spectrumTitleOf(7, 19, 19)).toBe(7);
  });
});

describe("au hasard (règle du moteur, `pick.rs`)", () => {
  it("un titre pas encore vu ; « En cours » tient", () => {
    expect(drawingStatus(null)).toBe("IsUnplayed");
    expect(drawingStatus("IsResumable")).toBe("IsResumable");
  });

  it("jamais deux fois de suite le même, sauf s'il est seul", () => {
    expect(deckOf(["a", "b", "c"], "b")).toEqual(["a", "c"]);
    expect(deckOf(["a"], "a")).toEqual(["a"]);
    expect(drawFrom(["a", "c"])).toEqual({ id: "a", deck: ["c"] });
    expect(drawFrom([])).toEqual({ id: null, deck: [] });
  });
});

describe("la soirée (règle du moteur, `evening.rs`)", () => {
  const evening = ["a", "b", "c"].map((itemId) => ({ itemId, name: itemId }));

  it("va de titre en titre et finit", () => {
    expect(eveningAfter(evening, "a")?.itemId).toBe("b");
    expect(eveningAfter(evening, "c")).toBeNull();
    expect(eveningBefore(evening, "b")?.itemId).toBe("a");
    expect(eveningBefore(evening, "a")).toBeNull();
    // Un titre ouvert par ailleurs n'a pas de suite.
    expect(eveningAfter(evening, "z")).toBeNull();
  });

  it("laisse de côté ce qui est vu, et s'arrête à quarante", () => {
    expect(eveningOf([{ id: 1, watched: true }, { id: 2, watched: false }])).toEqual([{ id: 2, watched: false }]);
    expect(eveningOf(Array.from({ length: 90 }, () => ({ watched: false })))).toHaveLength(EVENING_MOST);
  });

  it("sa durée est celle des films", () => {
    expect(moviesMinutes([{ movie: true, minutes: 128 }, { movie: false, minutes: 45 }, { movie: true, minutes: 12 }])).toBe(140);
    expect(moviesMinutes([{ movie: false, minutes: 45 }])).toBeNull();
  });
});

describe("les choix d'une bibliothèque", () => {
  it("les genres et les plateformes se cumulent, le reste se choisit", () => {
    expect(["genres", "platforms", "status", "years", "rating", "group", "sort"].filter(isManyChoice)).toEqual(["genres", "platforms"]);
  });

  it("les décennies de la bibliothèque, puis « Avant 1950 »", () => {
    const years = yearChoices(2026, new Set([2020, 2010, 2000, 1960, 1950, 1940, 1920]));
    expect(years.map((y) => y.decade)).toEqual([2020, 2010, 2000, 1960, 1950, null]);
    expect(years.at(-1)).toEqual({ id: BEFORE_ID, from: null, to: 1949, decade: null });
    expect(yearChoices(2026, new Set([2020])).map((y) => y.id)).toEqual(["decade:2020"]);
    expect(yearChoices(2026, null)).toHaveLength(9);
  });

  it("un tri retouché s'inverse, un autre prend son sens d'origine", () => {
    const added = { value: "DateCreated", order: "Descending" };
    expect(pickSort({ sortBy: "SortName", sortOrder: "Ascending" }, added)).toEqual({ sortBy: "DateCreated", sortOrder: "Descending" });
    expect(pickSort({ sortBy: "DateCreated", sortOrder: "Descending" }, added)).toEqual({ sortBy: "DateCreated", sortOrder: "Ascending" });
    expect(pickSort({ sortBy: "DateCreated", sortOrder: "Ascending" }, added)).toEqual({ sortBy: "DateCreated", sortOrder: "Descending" });
  });

  it("sans genres, les lettres ; la couleur reste la couleur", () => {
    expect(libraryGroupShown(undefined, undefined)).toBe("genre");
    expect(libraryGroupShown("genre", 0)).toBe("alpha");
    expect(libraryGroupShown("color", 0)).toBe("color");
  });
});
