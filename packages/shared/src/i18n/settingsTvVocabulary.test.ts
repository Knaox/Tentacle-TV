import { describe, expect, it } from "vitest";
import fr from "./locales/fr/settingsTv";
import en from "./locales/en/settingsTv";

type Words = { [key: string]: string | Words };
const flat = (words: Words, path = ""): [string, string][] =>
  Object.entries(words).flatMap(([key, value]) => (typeof value === "string" ? [[path + key, value] as [string, string]] : flat(value, `${path}${key}.`)));

/** Les mots des réglages des téléviseurs : les deux langues se répondent, et la typographie de l'artefact tient. */
describe("vocabulaire des réglages des téléviseurs", () => {
  const french = flat(fr);
  const english = flat(en);

  it("les mêmes clés dans les deux langues, aucune vide, les mêmes variables", () => {
    expect(english.map(([key]) => key).sort()).toEqual(french.map(([key]) => key).sort());
    const variables = (text: string) => (text.match(/{{\w+}}/g) ?? []).sort();
    const other = new Map(english);
    for (const [key, value] of french) {
      expect(value.trim(), key).not.toBe("");
      expect(variables(other.get(key) ?? ""), key).toEqual(variables(value));
    }
  });

  it("espace insécable devant la ponctuation double, apostrophes courbes, aucun tiret long", () => {
    for (const [key, value] of french) {
      expect(value, key).not.toMatch(/ [:;?!»]|« /);
      expect(value, key).not.toMatch(/['—]/);
    }
  });
});
