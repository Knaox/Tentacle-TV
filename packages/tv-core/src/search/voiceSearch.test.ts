import { describe, expect, it } from "vitest";
import { VOICE_QUERY_TTL_MS, spokenQuery, voiceQueryStep } from "./voiceSearch";

const step = (route: string | null, ageMs = 0, query = "dune") => voiceQueryStep({ query, ageMs, route });

describe("une phrase dictée hors du champ", () => {
  it("va à la recherche affichée, ou l'ouvre depuis un écran où l'on regarde", () => {
    expect(step("Search")).toBe("deliver");
    for (const route of ["Home", "Library", "MediaDetail", "SearchBrowse", "Player", "Settings"]) expect(step(route), route).toBe("openSearch");
  });

  it("ne contourne jamais une porte : profils, code PIN, jumelage, première configuration", () => {
    for (const route of ["Profiles", "PairCode", "ProfilePin", "PinSetup", "ParentalControls", "ManageProfiles", "RailSetup", "PhotoSetup", "AvatarGallery"]) {
      expect(step(route), route).toBe("wait");
    }
    expect(step(null)).toBe("wait");
    expect(step("UnÉcranNouveau")).toBe("wait");
  });

  it("s'oublie passé son délai, ou vide", () => {
    expect(step("Search", VOICE_QUERY_TTL_MS)).toBe("deliver");
    expect(step("Search", VOICE_QUERY_TTL_MS + 1)).toBe("drop");
    expect(step("Home", 0, "")).toBe("drop");
  });
});

describe("spokenQuery", () => {
  it("retire la ponctuation que la dictée pose à la fin, et rien d'autre", () => {
    expect(spokenQuery(" Le voyage  de Chihiro. ")).toBe("Le voyage de Chihiro");
    expect(spokenQuery("Où est Charlie ?")).toBe("Où est Charlie");
    expect(spokenQuery("Mr. Robot")).toBe("Mr. Robot");
    expect(spokenQuery("L'été…")).toBe("L'été");
    expect(spokenQuery("...")).toBe("...");
    expect(spokenQuery("   ")).toBe("");
  });
});
