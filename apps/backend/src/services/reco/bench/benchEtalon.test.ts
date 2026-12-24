import { describe, expect, it } from "vitest";
import { etalonTitleKey, eventsOf, parseEtalonPairs, parseEtalonProfiles, parseEtalonTitle } from "./benchEtalon";
import { etalonScoreAt, median, missCauseOf, ranksOf } from "./etalonMetrics";

describe("l'étalon des conseils", () => {
  it("lit un titre, son année et son type — un point-virgule sans espace n'en sépare pas deux", () => {
    expect(parseEtalonTitle("Dark (2017) tv")).toEqual({ title: "Dark", year: 2017, mediaType: "tv" });
    expect(etalonTitleKey(parseEtalonTitle("Heat (1995)"))).toBe("Heat (1995)");
    const [pair] = parseEtalonPairs("Inception (2010) > Steins;Gate (2011) tv; Memento (2000) | F9 (2021)");
    expect(pair.advice.map((a) => a.title)).toEqual(["Steins;Gate", "Memento"]);
    expect(pair.never[0].year).toBe(2021);
  });

  it("garde une ligne de titres sur trois pour le verdict", () => {
    const pairs = parseEtalonPairs(["A (2000) > B (2001)", "C (2000) > D (2001)", "E (2000) > F (2001)"].join("\n"));
    expect(pairs.map((p) => p.heldOut)).toEqual([false, false, true]);
  });

  it("lit un profil : historique, conseils, jamais, univers écartés", () => {
    const [p] = parseEtalonProfiles("@ x | Un profil\nH+ Dark (2017) tv ep=8 j=40\nH- F9 (2021)\n+ 1899 (2022) tv : mêmes auteurs\n! Riverdale (2017) tv : ados\n!! anime, kidsAnimation");
    expect(p.history[0]).toMatchObject({ signal: "loved", episodes: 8, daysAgo: 40, mediaType: "tv" });
    expect(p.advice[0].why).toBe("mêmes auteurs");
    expect(p.neverUniverses).toEqual(["anime", "kidsAnimation"]);
    // Un titre que TMDB ne connaît pas sort du compte, sans casser le profil.
    expect(eventsOf(p, (t) => (t.title === "Dark" ? "tv:70523" : null))).toEqual([{ key: "tv:70523", title: "Dark", signal: "loved", episodes: 8, daysAgo: 40 }]);
  });

  it("compte les conseils et les intrus des premières places", () => {
    const served = ["a", "b", "c", "d"].map((key) => ({ key }));
    const score = etalonScoreAt(served, 3, new Set(["a", "d"]), (key) => key === "c");
    expect(score).toEqual({ hits: 1, precision: 1 / 3, intruders: ["c"] });
    expect(ranksOf(["d", "z"], ["a", "d"])).toEqual([1, null]);
    expect(median([5, 1, 3])).toBe(3);
  });

  it("dit pourquoi un conseil manque, de l'amont à l'aval", () => {
    expect(missCauseOf({ served: false, poolRank: null, window: 80, capped: false })).toBe("hors-vivier");
    expect(missCauseOf({ served: false, poolRank: 200, window: 80, capped: false })).toBe("mal-noté");
    expect(missCauseOf({ served: false, poolRank: 10, window: 80, capped: true })).toBe("plafond");
    expect(missCauseOf({ served: false, poolRank: 10, window: 80, capped: false })).toBe("tirage");
  });
});
