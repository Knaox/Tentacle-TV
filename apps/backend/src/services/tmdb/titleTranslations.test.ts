import { describe, expect, it } from "vitest";
import { readableTitle, slimTranslations, titleIn } from "./titleTranslations";

describe("titres traduits d'une fiche TMDB", () => {
  const raw = {
    translations: [
      { iso_639_1: "fr", iso_3166_1: "CA", data: { title: "Le Prestige (Québec)" } },
      { iso_639_1: "fr", iso_3166_1: "FR", data: { title: "Le Prestige" } },
      { iso_639_1: "de", iso_3166_1: "DE", data: { title: "" } },
      { iso_639_1: "es", iso_3166_1: "ES", data: { name: "El truco final" } },
    ],
  };

  it("ne garde que les langues qui ont un titre", () => {
    expect(slimTranslations(raw)).toEqual({ "fr-CA": "Le Prestige (Québec)", "fr-FR": "Le Prestige", "es-ES": "El truco final" });
    expect(slimTranslations(undefined)).toEqual({});
  });

  it("prend la région exacte, sinon celle du pays de la langue, sinon n'importe laquelle", () => {
    const titles = slimTranslations(raw);
    expect(titleIn(titles, "fr-CA")).toBe("Le Prestige (Québec)");
    expect(titleIn(titles, "fr-BE")).toBe("Le Prestige");
    expect(titleIn(titles, "es-MX")).toBe("El truco final");
    expect(titleIn(titles, "de-DE")).toBeNull();
    expect(titleIn(undefined, "fr-FR")).toBeNull();
  });

  it("préfère l'anglais à un titre original que le lecteur ne peut pas lire", () => {
    expect(readableTitle("मुन्ना भाई एम बी बी एस", "Munna Bhai M.B.B.S.", "fr-FR")).toBe("Munna Bhai M.B.B.S.");
    expect(readableTitle("Amélie", "Amelie", "fr-FR")).toBe("Amélie");
    expect(readableTitle("千と千尋の神隠し", "Spirited Away", "ja-JP")).toBe("千と千尋の神隠し");
    expect(readableTitle("기생충", "기생충", "fr-FR")).toBe("기생충");
    expect(readableTitle("【OSHI NO KO】", "Oshi no Ko", "fr-FR")).toBe("【OSHI NO KO】");
  });
});
