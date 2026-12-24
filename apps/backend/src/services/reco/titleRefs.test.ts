import { describe, expect, it } from "vitest";
import { RECO_TITLES_MAX } from "./recoPageTypes";
import { parseTitleRefs } from "./titleRefs";

const ID = "0a1b2c3d4e5f60718293a4b5c6d7e8f9";

describe("parseTitleRefs", () => {
  it("lit un identifiant Jellyfin, avec ou sans tirets, et une clé TMDB ; la référence reste celle du client", () => {
    const dashed = "0A1B2C3D-4E5F-6071-8293-A4B5C6D7E8F9";
    expect(parseTitleRefs([ID, dashed, "movie:603", "tv:1399"])).toEqual([
      { ref: ID, itemId: ID },
      { ref: dashed, itemId: ID },
      { ref: "movie:603", mediaType: "movie", tmdbId: 603 },
      { ref: "tv:1399", mediaType: "tv", tmdbId: 1399 },
    ]);
  });

  it("saute ce qui n'est pas une référence, et les doublons", () => {
    expect(parseTitleRefs(["movie:0", "person:12", "../x", 12, null, "movie:603", "movie:603"])).toHaveLength(1);
  });

  it("refuse ce qui n'est pas une liste, ou une liste trop longue", () => {
    expect(parseTitleRefs(undefined)).toBeNull();
    expect(parseTitleRefs({ 0: "movie:603" })).toBeNull();
    expect(parseTitleRefs(Array.from({ length: RECO_TITLES_MAX + 1 }, (_, i) => `movie:${i + 1}`))).toBeNull();
  });
});
