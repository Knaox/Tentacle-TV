import { describe, expect, it } from "vitest";
import fr from "./locales/fr/extensionViews";
import en from "./locales/en/extensionViews";

/** Les mots que l'app ajoute aux vues d'une extension : mêmes clés, mêmes variables, et aucun que l'examen d'Apple refuserait. */
const variables = (text: string) => [...text.matchAll(/\{\{(\w+)\}\}/g)].map(([, name]) => name).sort();

describe("extensionViews — vocabulaire", () => {
  const FR = fr as Record<string, string>;
  const EN = en as Record<string, string>;
  it("a les mêmes clés et les mêmes variables dans les deux langues", () => {
    expect(Object.keys(EN).sort()).toEqual(Object.keys(FR).sort());
    for (const key of Object.keys(FR)) expect(variables(EN[key]), key).toEqual(variables(FR[key]));
  });
  it("ne dit jamais « téléchargement »", () => {
    for (const text of [...Object.values(FR), ...Object.values(EN)]) expect(text).not.toMatch(/t[ée]l[ée]charg|download/i);
  });
});
