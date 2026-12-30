import { describe, expect, it } from "vitest";
import { RULER_REMOVE_INDEX, rulerAimAfter, rulerCenterIndex, rulerLabelAfter, rulerScore, rulerStar, rulerStep } from "./ratingRuler";

describe("la visée de l'échelle", () => {
  it("suit le cran focalisé", () => {
    expect(rulerAimAfter(null, 6, true)).toBe(6);
    expect(rulerAimAfter(6, "remove", true)).toBe("remove");
  });

  it("au flou, ne tombe que si c'était elle", () => {
    expect(rulerAimAfter(6, 6, false)).toBeNull();
    expect(rulerAimAfter(7, 6, false)).toBe(7);
  });
});

describe("le centre de l'échelle", () => {
  it("est la visée, sinon la note posée, sinon 5", () => {
    expect(rulerCenterIndex(8, 3)).toBe(7);
    expect(rulerCenterIndex(null, 3)).toBe(2);
    expect(rulerCenterIndex(null, null)).toBe(4);
  });

  it("place le retrait après le 10", () => {
    expect(rulerCenterIndex("remove", 3)).toBe(RULER_REMOVE_INDEX);
    expect(RULER_REMOVE_INDEX).toBe(10);
  });
});

describe("la note écrite en grand", () => {
  it("dit toujours le cran du centre : la visée, sinon la note posée, sinon 5", () => {
    expect(rulerScore(8, 6, false)).toBe(8);
    expect(rulerScore(null, 6, false)).toBe(6);
    expect(rulerScore(null, null, false)).toBe(5);
  });

  it("« … » au retrait visé, et tant que la note se résout", () => {
    expect(rulerScore("remove", 6, false)).toBeNull();
    expect(rulerScore("remove", null, false)).toBeNull();
    expect(rulerScore(7, 6, true)).toBeNull();
  });
});

describe("ce qui nomme la note", () => {
  it("dit le dernier OK : enregistrée, ou pas encore noté", () => {
    expect(rulerLabelAfter(7)).toBe("saved");
    expect(rulerLabelAfter(null)).toBe("unrated");
  });
});

describe("les cinq étoiles", () => {
  const drawn = (score: number | null) => [1, 2, 3, 4, 5].map((star) => rulerStar(score, star));

  it("une étoile vaut deux points, la moitié d'une se voit", () => {
    expect(drawn(5)).toEqual(["full", "full", "half", "empty", "empty"]);
    expect(drawn(1)).toEqual(["half", "empty", "empty", "empty", "empty"]);
    expect(drawn(10)).toEqual(["full", "full", "full", "full", "full"]);
  });

  it("sans note : cinq étoiles éteintes", () => {
    expect(drawn(null)).toEqual(["empty", "empty", "empty", "empty", "empty"]);
  });
});

describe("GAUCHE et DROITE sur l'échelle", () => {
  it("passent au cran voisin", () => {
    expect(rulerStep(5, "droite")).toBe(6);
    expect(rulerStep(5, "gauche")).toBe(4);
  });

  it("DROITE bute sur le retrait, toujours là", () => {
    expect(rulerStep(10, "droite")).toBe("remove");
    expect(rulerStep("remove", "droite")).toBe("remove");
  });

  it("GAUCHE bute sur 1, et revient du retrait sur 10", () => {
    expect(rulerStep(1, "gauche")).toBe(1);
    expect(rulerStep("remove", "gauche")).toBe(10);
  });

  it("HAUT et BAS ne se jouent pas sur l'échelle (les gestes, en lignes, sont dessous)", () => {
    expect(rulerStep(5, "haut")).toBe(5);
    expect(rulerStep(5, "bas")).toBe(5);
  });
});
