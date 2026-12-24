import { describe, expect, it } from "vitest";
import { foreignness, languageLoyalty, shunsAnimation } from "./languageLoyalty";

const titles = (...languages: string[]) => languages.map((language) => ({ language, weight: 1 }));

describe("la fidélité à un cinéma", () => {
  it("naît d'une langue qui domine nettement ce qu'il aime", () => {
    expect(languageLoyalty(titles("ko", "ko", "ko", "ko", "ko"))).toEqual({ language: "ko", strength: 1 });
    expect(languageLoyalty(titles("fr", "fr", "fr", "fr", "en"))!.strength).toBeGreaterThan(0.4);
    expect(languageLoyalty(titles("fr", "fr", "fr", "en", "en"))).toBeNull();
  });

  it("l'anglais n'est pas un choix, et trois titres ne font pas une fidélité", () => {
    expect(languageLoyalty(titles("en", "en", "en", "en", "en", "en"))).toBeNull();
    expect(languageLoyalty(titles("fr", "fr", "fr"))).toBeNull();
  });

  it("n'éloigne que ce qui vient d'ailleurs, jamais un titre dont la langue est inconnue", () => {
    const loyalty = languageLoyalty(titles("ko", "ko", "ko", "ko", "ko"));
    expect(foreignness(loyalty, ["genre:18", "lang:en"])).toBe(1);
    expect(foreignness(loyalty, ["genre:18", "lang:ko"])).toBe(0);
    expect(foreignness(loyalty, ["genre:18"])).toBe(0);
    expect(foreignness(null, ["lang:en"])).toBe(0);
  });

  it("reconnaît qui ne regarde jamais d'animation, à condition d'en savoir assez", () => {
    const loved = (animated: number, live: number) => [...Array<boolean>(animated).fill(true), ...Array<boolean>(live).fill(false)].map((a) => ({ animated: a, weight: 1 }));
    expect(shunsAnimation(loved(0, 10))).toBe(true);
    expect(shunsAnimation(loved(1, 9))).toBe(false);
    expect(shunsAnimation(loved(0, 5))).toBe(false);
  });
});
