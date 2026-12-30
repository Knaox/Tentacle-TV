import { describe, expect, it } from "vitest";
import { tvDuration, tvEpisodeCode, tvRating, tvRuntime, tvTimeLeft } from "./facts";

const MINUTE = 60 * 10_000_000;

describe("les mots d'un titre", () => {
  it("une durée : « 2 h 08 », « 41 min », jamais « 0 min » ni « 60 min »", () => {
    expect(tvDuration(128)).toBe("2 h 08");
    expect(tvDuration(120)).toBe("2 h 00");
    expect(tvDuration(41.4)).toBe("41 min");
    expect(tvDuration(0.2)).toBe("1 min");
    expect(tvDuration(59.7)).toBe("1 h 00");
    expect(tvDuration(119.6)).toBe("2 h 00");
  });

  it("la durée d'un titre de Jellyfin", () => {
    expect(tvRuntime(128 * MINUTE)).toBe("2 h 08");
    for (const none of [0, null, undefined]) expect(tvRuntime(none)).toBeNull();
  });

  it("ce qu'il en reste", () => {
    // Spring, 7,73 minutes, lu à 41 % : 5 minutes, comme dans l'artefact.
    expect(tvTimeLeft(7.73 * MINUTE, 41)).toBe("5 min");
    expect(tvTimeLeft(200 * MINUTE, 36.5)).toBe("2 h 07");
    for (const percent of [0, 100, null, undefined]) expect(tvTimeLeft(100 * MINUTE, percent)).toBeNull();
    expect(tvTimeLeft(null, 40)).toBeNull();
  });

  it("une note, à la virgule en français", () => {
    expect(tvRating(8.1, "fr")).toBe("8,1");
    expect(tvRating(7, "fr-FR")).toBe("7,0");
    expect(tvRating(7.04, "en")).toBe("7.0");
  });

  it("le repère d'un épisode", () => {
    expect(tvEpisodeCode(1, 2, "fr")).toBe("S1 · É2");
    expect(tvEpisodeCode(1, 2, "en-GB")).toBe("S1 · E2");
    expect(tvEpisodeCode(null, 4, "fr")).toBe("S? · É4");
  });
});
