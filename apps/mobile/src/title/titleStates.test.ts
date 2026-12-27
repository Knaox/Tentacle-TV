import { describe, expect, it } from "vitest";
import type { TitleSheetView } from "@tentacle-tv/core/generated/TitleSheetView";
import { changes, statesOf, statesOfFiche } from "./titleStates";

const view = (state: Partial<TitleSheetView>) => ({ watchlist: false, favorite: false, watched: false, ...state }) as TitleSheetView;
const userData = { played: true, favorite: true, watchlist: false, progressPercent: 0, resumeAt: null };

describe("ce qu'on sait d'un titre", () => {
  it("la fiche d'un film dit ses trois états avant ses gestes", () => {
    expect(statesOfFiche({ kind: "Movie", userData })).toEqual({ watchlist: false, favorite: true, played: true });
  });

  it("la liste et le favori d'un épisode sont ceux de sa série : la fiche de l'épisode ne les dit pas", () => {
    expect(statesOfFiche({ kind: "Episode", userData })).toEqual({ played: true });
  });

  it("« j'aime », touché avant la réponse, ne retire pas un favori déjà là", () => {
    expect(changes(view({ favorite: true }), "favorite", true)).toBe(false);
    expect(changes(view({ favorite: false }), "favorite", true)).toBe(true);
  });

  it("ma liste et le favori sont deux états : l'un ne parle jamais pour l'autre", () => {
    expect(statesOf(view({ watchlist: true }))).toEqual({ watchlist: true, favorite: false, played: false });
    expect(changes(view({ watchlist: true }), "favorite", true)).toBe(true);
  });
});
