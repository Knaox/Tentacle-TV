import { describe, expect, it } from "vitest";
import { heldAsked, withAsked } from "./askedHold";

describe("un titre demandé ne quitte pas sa rangée sous le focus", () => {
  const asked = withAsked(null, "reco:forYou", "movie:603");

  it("reste tant que le focus est dans sa rangée, ou sur une feuille posée dessus", () => {
    for (const key of ["reco:forYou:0", "reco:forYou:7", "sheet:season:1", "sheet:apply"]) expect(heldAsked(asked, key)).toBe(asked);
  });

  it("part quand le focus en sort : une autre rangée, la scène, la barre", () => {
    for (const key of ["reco:trending:0", "library:films:2", "hero:primary", "hero:2", "nav:Home"]) expect(heldAsked(asked, key)).toBeNull();
    expect(heldAsked(null, "nav:Home")).toBeNull();
  });

  it("deux demandes dans la même rangée sont tenues ensemble ; une autre rangée recommence", () => {
    const two = withAsked(asked, "reco:forYou", "tv:1399");
    expect(two.keys).toEqual(["movie:603", "tv:1399"]);
    expect(withAsked(two, "reco:forYou", "tv:1399")).toBe(two);
    expect(withAsked(two, "forYou", "movie:9")).toEqual({ row: "forYou", keys: ["movie:9"] });
  });
});
