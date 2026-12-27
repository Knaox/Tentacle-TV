import { beforeAll, describe, expect, it } from "vitest";
import { i18n, initI18n } from "@tentacle-tv/shared";
import type { CardModel } from "@tentacle-tv/core/generated/CardModel";
import { captionText, durationText, episodeOfText, episodeText, leftText, noteText, phraseText, whyText } from "./words";

const t = ((key: string, params?: object) => i18n.t(key, params as never)) as never;
const card = (item: object, more: object = {}) => ({ item, latestCaption: null, episodeCode: null, ...more }) as unknown as CardModel;

describe("les mots d'un titre", () => {
  beforeAll(() => { initI18n({ lng: "fr" }); });

  it("écrit le temps et la note comme la langue", () => {
    expect(durationText(t, 45)).toBe("45 min");
    expect(durationText(t, 100)).toBe("1 h 40");
    expect(leftText(t, { hours: 1, minutes: 5 })).toBe("Reste 1 h 05");
    expect(leftText(t, null)).toBeUndefined();
    expect([noteText(7.62, "fr"), noteText(7.62, "en"), noteText(0, "fr")]).toEqual(["7,6", "7.6", undefined]);
  });

  it("dit où l'on en est d'une série, hors-série compris", () => {
    expect(episodeText(t, { season: 1, episode: 3, name: "Llamigos" })).toBe("Saison 1, épisode 3 · Llamigos");
    expect(episodeText(t, { season: null, episode: 2, name: null })).toBe("Hors-série 2");
    expect(episodeText(t, { season: null, episode: null, name: "Pilote" })).toBe("Pilote");
    expect(episodeOfText(t, card({ SeriesName: "Caminandes", ParentIndexNumber: 1, IndexNumber: 3 }))).toBe("Caminandes, saison 1, épisode 3");
  });

  it("dit ce qu'une carte regroupée apporte, sinon l'année", () => {
    expect(captionText(t, card({ Type: "Movie", ProductionYear: 1958 }))).toBe("1958");
    expect(captionText(t, card({ Type: "Series" }, { latestCaption: [{ key: "cards:newEpisodes", count: 3 }] }))).toContain("3");
  });

  it("traduit une phrase du moteur de l'intérieur vers l'extérieur, avec son repli", () => {
    const list = { key: "whyList2", params: [{ name: "a", value: { kind: "text", value: "Spring" } }, { name: "b", value: { kind: "text", value: "Charge" } }], fallback: null } as const;
    expect(phraseText(t, { key: "whySimilarLoved", params: [{ name: "titles", value: { kind: "phrase", value: list as never } }], fallback: null })).toBe("Parce que vous avez adoré Spring et Charge");
    expect(phraseText(t, { key: "clefInconnue", params: [], fallback: "Policier" })).toBe("Policier");
    expect(whyText(t, null, { key: "reasonGenre", paramName: "name", paramValue: "Drama", paramKey: "genreLabel_18" })).toBe("Parce que vous aimez le genre Drame");
    expect(whyText(t, null, null)).toBeUndefined();
  });
});
