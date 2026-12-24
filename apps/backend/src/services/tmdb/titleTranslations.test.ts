import { describe, expect, it } from "vitest";
import { slimTranslations, titleIn } from "./titleTranslations";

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
});
