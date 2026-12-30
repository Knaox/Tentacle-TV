import { describe, expect, it } from "vitest";
import { openCardLine } from "./openCardLine";

describe("la ligne d'infos de la carte ouverte", () => {
  it("un film : son année, puis sa durée et un seul genre quand les détails arrivent", () => {
    expect(openCardLine("1958", false, [])).toBe("1958");
    expect(openCardLine("1958", false, ["1958", "2h 08min", "Thriller, Drame"])).toBe("1958 · 2h 08min · Thriller");
  });

  it("une série : ses saisons ; une carte regroupée garde ce qu'elle annonce", () => {
    expect(openCardLine("2019", false, ["2019", "3 saisons", "Drame, Romance"])).toBe("2019 · 3 saisons · Drame");
    expect(openCardLine("3 nouveaux épisodes", false, ["2019", "3 saisons", "Drame"])).toBe("3 nouveaux épisodes · 2019 · 3 saisons · Drame");
  });

  it("un prochain épisode, un épisode déjà vu : son repère et son nom, une seule fois", () => {
    const facts = ["S5 · E2 · La casa du papier A4", "2021", "3min"];
    expect(openCardLine("S5 · E2 — La casa du papier A4", false, facts)).toBe("S5 · E2 — La casa du papier A4 · 2021 · 3min");
    // La même légende, écrite avec un point (les derniers ajouts).
    expect(openCardLine("S5 · E2 · La casa du papier A4", false, facts)).toBe("S5 · E2 · La casa du papier A4 · 2021 · 3min");
  });

  it("une reprise d'épisode : le repère, puis son nom rendu par les détails ; le reste se lit au pied", () => {
    expect(openCardLine("S5 · E2 — Reste 2 min", true, [])).toBe("S5 · E2");
    expect(openCardLine("S5 · E2 — Reste 2 min", true, ["S5 · E2 · La casa du papier A4", "2021", "3min"])).toBe("S5 · E2 — La casa du papier A4 · 2021 · 3min");
    expect(openCardLine("2005 — Reste 127 min", true, ["2005", "2h 08min", "Drame, Romance"])).toBe("2005 · 2h 08min · Drame");
  });

  it("le nom d'un épisode garde ses virgules et ses tirets", () => {
    expect(openCardLine("S1 · E2 — I, croquette", false, ["S1 · E2 · I, croquette", "2013", "22min"])).toBe("S1 · E2 — I, croquette · 2013 · 22min");
    expect(openCardLine("S1 · E2 — Avant — Après", false, ["S1 · E2 · Avant — Après", "2013"])).toBe("S1 · E2 — Avant — Après · 2013");
    expect(openCardLine(undefined, false, ["S1 · E2 · I, croquette", "2013"])).toBe("S1 · E2 · I, croquette · 2013");
  });

  it("deux épisodes voisins ne se confondent pas ; un épisode sans nom non plus", () => {
    expect(openCardLine("S5 · E1", false, ["S5 · E12 · Le Dernier"])).toBe("S5 · E1 · S5 · E12 · Le Dernier");
    expect(openCardLine("S5 · E2", false, ["S5 · E2", "2021"])).toBe("S5 · E2 · 2021");
    expect(openCardLine(undefined, false, [])).toBe("");
  });
});
