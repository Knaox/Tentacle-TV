import { describe, expect, it } from "vitest";
import {
  TIME_BUDGET_MOST, TIME_BUDGET_STOPS, TIME_BUDGET_TOP, timeBudgetEnd, timeBudgetEndless, timeBudgetFirstShown, timeBudgetFits, timeBudgetKept,
  timeBudgetPickOf, timeBudgetPicks, timeBudgetShare, timeBudgetStopOf, timeBudgetText, type TimeBudgetItemLike,
} from "./timeBudget";

const MINUTE = 60 * 10_000_000;
const film = (Id: string, minutes: number, seen: { at?: number; played?: boolean } = {}): TimeBudgetItemLike => ({
  Id, Type: "Movie", Name: Id, RunTimeTicks: minutes * MINUTE, UserData: { PlaybackPositionTicks: (seen.at ?? 0) * MINUTE, Played: seen.played ?? false },
});
const shown = (picks: ReturnType<typeof timeBudgetPicks>) => picks.map((pick) => [pick.id, pick.minutes]);

// Les cas du moteur (`time_budget/scale.rs`, `pick.rs`, `mod.rs`) : les mêmes réponses.
describe("la glissière du temps, comme le moteur", () => {
  it("fine pour les épisodes, elle finit à trois heures cinquante", () => {
    expect([TIME_BUDGET_STOPS[0], TIME_BUDGET_STOPS[11], TIME_BUDGET_STOPS[12]]).toEqual([5, 60, 70]);
    expect(TIME_BUDGET_STOPS.at(-1)).toBe(TIME_BUDGET_TOP);
    expect(TIME_BUDGET_STOPS).toHaveLength(26);
    for (const mark of [30, 60, 90, 100, 120, 180, 230]) expect(TIME_BUDGET_STOPS).toContain(mark);
  });

  it("un temps gardé retrouve son cran, une valeur illisible vaut une heure quarante", () => {
    const at = (raw: string | null) => TIME_BUDGET_STOPS[timeBudgetKept(raw)];
    expect([at(null), at("45"), at("300"), at("n'importe quoi"), at("")]).toEqual([100, 45, 230, 100, 100]);
    expect(TIME_BUDGET_STOPS[timeBudgetStopOf(85)]).toBe(80);
    expect([timeBudgetEndless(230), timeBudgetEndless(210)]).toEqual([true, false]);
  });

  it("ce qui est commencé l'emporte sur le même titre ailleurs, et le plus court vient d'abord", () => {
    const picks = timeBudgetPicks({ library: [film("a", 120)], reco: [film("b", 90)], resume: [film("a", 120, { at: 108 })], nextUp: [film("c", 24)] });
    expect(shown(picks)).toEqual([["a", 12], ["c", 24], ["b", 90]]);
    expect(picks[0].started).toBe(true);
    expect([timeBudgetFits(picks, 24), timeBudgetFits(picks, 11)]).toEqual([2, 0]);
  });

  it("une page chargée garde les plus attendus", () => {
    const crowd = Array.from({ length: 50 }, (_, n) => film(`l${n}`, 90));
    const picks = timeBudgetPicks({ library: crowd, resume: [film("reprise", 200)] });
    expect(picks).toHaveLength(TIME_BUDGET_MOST);
    expect(picks.some((pick) => pick.id === "reprise")).toBe(true);
  });

  it("les films fleuves rejoignent les autres, quel que soit leur nombre", () => {
    const crowd = Array.from({ length: 40 }, (_, n) => film(`e${n}`, 20 + n));
    const picks = timeBudgetPicks({ nextUp: crowd, long: [film("fleuve", 270), film("e3", 23), film("court", 95)] });
    expect(picks).toHaveLength(TIME_BUDGET_MOST + 1);
    expect(picks.at(-1)?.id).toBe("fleuve");
  });

  it("chaque cran dit combien de titres tiennent, le dernier les prend tous", () => {
    const picks = [12, 95, 280].map((minutes) => ({ minutes }));
    expect([10, 15, 100, 210, 230].map((minutes) => timeBudgetFits(picks, minutes))).toEqual([0, 1, 2, 2, 3]);
  });

  it("une série entière, un titre déjà vu, une durée inconnue n'y sont pas", () => {
    expect(timeBudgetPickOf({ ...film("s", 40), Type: "Series" }, "reco")).toBeNull();
    expect(timeBudgetPickOf(film("vu", 90, { played: true }), "library")).toBeNull();
    expect(timeBudgetPickOf({ ...film("x", 0) }, "library")).toBeNull();
    // Vu, mais recommencé : il en reste.
    expect(timeBudgetPickOf(film("revu", 90, { played: true, at: 30 }), "resume")).toMatchObject({ minutes: 60, started: true });
  });

  it("l'horloge passe minuit", () => {
    expect(timeBudgetEnd(17 * 60 + 10, 100)).toBe("18 h 50");
    expect(timeBudgetEnd(23 * 60 + 30, 45)).toBe("0 h 15");
  });
});

describe("ce que l'artefact en dessine", () => {
  it("1 h 40 remplit la barre à 43 %", () => {
    expect(timeBudgetText(100)).toBe("1 h 40");
    expect(Math.round(timeBudgetShare(100) * 100)).toBe(43);
    expect(timeBudgetShare(300)).toBe(1);
  });

  it("les affiches ne défilent que si les titres allumés ne tiennent plus à l'écran", () => {
    expect(timeBudgetFirstShown(13, 19, 13)).toBe(0);
    expect(timeBudgetFirstShown(16, 19, 13)).toBe(3);
    expect(timeBudgetFirstShown(0, 19, 13)).toBe(0);
    expect(timeBudgetFirstShown(30, 19, 13)).toBe(6);
  });
});
