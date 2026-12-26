import { describe, expect, it } from "vitest";
import { episodeRanges, openingRange } from "./episodeRanges";

const season = (count: number, seen: number) => Array.from({ length: count }, (_, i) => ({ id: `e${i + 1}`, watched: i < seen }));

describe("une saison longue, par tranches", () => {
  it("ne découpe pas une saison ordinaire", () => {
    expect(episodeRanges(0)).toEqual([]);
    expect(episodeRanges(13)).toHaveLength(1);
    expect(episodeRanges(24)).toEqual([{ key: "0", start: 0, end: 24 }]);
  });

  it("couvre trois cents épisodes sans trou ni doublon", () => {
    const ranges = episodeRanges(300);
    expect(ranges).toHaveLength(15);
    ranges.forEach((range, i) => expect(range.start).toBe(i === 0 ? 0 : ranges[i - 1]!.end));
    expect(ranges.at(-1)!.end).toBe(300);
  });

  it("s'ouvre sur l'épisode à reprendre, sinon sur le premier qu'on n'a pas vu", () => {
    const ranges = episodeRanges(300);
    expect(openingRange(season(300, 0), ranges, "e151")).toBe("140");
    expect(openingRange(season(300, 45), ranges, null)).toBe("40");
    expect(openingRange(season(300, 300), ranges, null)).toBe("0");
    expect(openingRange(season(300, 45), ranges, "autre saison")).toBe("40");
  });
});
