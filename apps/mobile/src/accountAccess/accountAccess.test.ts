import { describe, expect, it } from "vitest";
import { deviceZone, type OffsetAt } from "./deviceZone";
import { isPlaybackRoute } from "./playbackRoute";

describe("accès du compte sur le mobile", () => {
  it("le lecteur et la bande-annonce se ferment ; le reste demeure", () => {
    expect(isPlaybackRoute("/watch/abc")).toBe(true);
    expect(isPlaybackRoute("/trailer")).toBe(true);
    expect(isPlaybackRoute("/media/abc")).toBe(false);
    expect(isPlaybackRoute("/watchlist")).toBe(false);
  });

  it("le changement d'heure qui approche se dit, à son heure", () => {
    // Le 28 mars 2027 à 1 h UTC, Paris passe de +60 à +120.
    const change = Date.UTC(2027, 2, 28, 1);
    const paris: OffsetAt = (at) => (at >= change ? 120 : 60);
    expect(deviceZone(Date.UTC(2027, 2, 24, 17, 20), paris)).toEqual({ offsetMinutes: 60, changes: [{ at: change, offsetMinutes: 120 }] });
    expect(deviceZone(Date.UTC(2027, 0, 1, 6), paris)).toEqual({ offsetMinutes: 60, changes: [] });
  });
});
