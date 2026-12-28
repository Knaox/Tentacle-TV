import { describe, expect, it } from "vitest";
import { placeOf, type Places } from "./periods";

const start: Places = { value: "2026-12-21", index: 0, at: { 0: "2026-12-21" } };

describe("la place des périodes", () => {
  it("la suivante est à droite, la précédente à gauche", () => {
    const here = placeOf(start, "2026-12-21", "2026-12-14", "2026-12-28");
    expect(placeOf(here, "2026-12-28", null, null).index).toBe(1);
    expect(placeOf(here, "2026-12-14", null, null).index).toBe(-1);
  });

  it("la semaine quittée garde sa place tant que la nouvelle n'a pas dit ses voisines : on peut revenir", () => {
    const here = placeOf(start, "2026-12-21", "2026-12-14", "2026-12-28");
    const there = placeOf(here, "2026-12-28", null, null);
    expect(there.at[0]).toBe("2026-12-21");
    expect(placeOf(there, "2026-12-21", null, null).index).toBe(0);
  });

  it("un retour lointain glisse d'un pas, du bon côté", () => {
    const far = placeOf(start, "2027-03-01", null, null);
    expect(far.index).toBe(1);
    expect(placeOf(far, "2026-12-28", "2026-12-21", "2027-01-04")).toMatchObject({ index: 0, at: { 0: "2026-12-28", [-1]: "2026-12-21", 1: "2027-01-04" } });
  });

  it("rien n'a changé : le même objet, aucun rendu de plus", () => {
    const here = placeOf(start, "2026-12-21", "2026-12-14", "2026-12-28");
    expect(placeOf(here, "2026-12-21", "2026-12-14", "2026-12-28")).toBe(here);
  });
});
