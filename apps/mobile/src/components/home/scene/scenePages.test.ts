import { describe, expect, it } from "vitest";
import type { SceneTitle } from "@tentacle-tv/core/generated/SceneTitle";
import { pageOf, scenePages } from "./scenePages";

const list = (...ids: string[]) => ids.map((id) => ({ id }) as SceneTitle);
const ids = (pages: readonly { id: string }[]) => pages.map(({ id }) => id).join("");

describe("les pages de la scène de l'accueil", () => {
  it("toute fiche de la rangée a sa page, bandeau de reprise ou non", () => {
    expect(ids(scenePages({ titles: list("a", "b"), resume: list("a", "b", "c") }))).toBe("abc");
    expect(ids(scenePages({ titles: list("x", "y"), resume: list("a", "x") }))).toBe("xya");
  });
  it("la page choisie suit son titre : revenir d'un film ne montre pas un autre film", () => {
    expect(pageOf(list("c", "a", "b"), { id: "c", page: 2 })).toBe(0);
    expect(pageOf(list("a", "b"), { id: "c", page: 2 })).toBe(1);
    expect(pageOf(list("a", "b"), { id: null, page: 0 })).toBe(0);
    expect(pageOf([], { id: "c", page: 2 })).toBe(0);
  });
});
