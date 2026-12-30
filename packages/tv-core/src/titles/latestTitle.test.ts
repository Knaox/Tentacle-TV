import { describe, expect, it } from "vitest";
import { latestTitleOf } from "./latestTitle";

describe("« Derniers … »", () => {
  it("le nom de la bibliothèque s'accorde et se met dans la phrase", () => {
    expect(latestTitleOf("Films")).toEqual({ agreement: "masculine", name: "films" });
    expect(latestTitleOf("Courts métrages")).toEqual({ agreement: "masculine", name: "courts métrages" });
    expect(latestTitleOf("Séries")).toEqual({ agreement: "feminine", name: "séries" });
    expect(latestTitleOf("Films d'animation")).toEqual({ agreement: "masculine", name: "films d'animation" });
    expect(latestTitleOf(" FILMS ")).toEqual({ agreement: "masculine", name: "films" });
  });

  it("un nom à soi garde la phrase neutre", () => {
    for (const name of ["Chez Mamie", "4K", "TV Shows", "La cinémathèque", ""]) expect(latestTitleOf(name)).toBeNull();
  });
});
