import { createInstance } from "i18next";
import { describe, expect, it } from "vitest";
import { countsIn } from "./useCounts";

const plain = (text: string) => text.replace(/[\u00a0\u202f]/g, " ");

describe("un compte dans une phrase", () => {
  it("porte les milliers de sa langue, et garde son pluriel", async () => {
    const i18n = createInstance();
    await i18n.init({ lng: "fr", resources: {
      fr: { translation: { titles_one: "{{count}} titre", titles_other: "{{count}} titres" } },
      en: { translation: { titles_one: "{{count}} title", titles_other: "{{count}} titles" } },
    } });
    const say = (locale: string, count: number) => plain(i18n.getFixedT(locale)("titles", countsIn(locale).counted(count)));
    expect([say("fr", 1), say("fr", 38), say("fr", 3000)]).toEqual(["1 titre", "38 titres", "3 000 titres"]);
    expect([say("en", 1), say("en", 3000)]).toEqual(["1 title", "3,000 titles"]);
  });

  it("ne se coupe pas en bout de ligne", () => {
    expect(countsIn("fr").written(3000)).not.toContain(" ");
  });
});
