import { describe, expect, it } from "vitest";
import fr from "./locales/fr/familyAdmin";
import en from "./locales/en/familyAdmin";
import { FAMILY_ERROR_STATUS } from "../family/familyProtocol";

/** L'espace `familyAdmin` (« Familles du serveur ») : mêmes clés, mêmes variables, et un texte
 *  pour chaque refus que les routes de l'administration peuvent rendre. */

const placeholders = (text: string): string[] => [...text.matchAll(/\{\{(\w+)\}\}/g)].map((m) => m[1]).sort();

describe("familyAdmin — vocabulaire", () => {
  it("les deux langues ont exactement les mêmes clés et les mêmes variables", () => {
    expect(Object.keys(en).sort()).toEqual(Object.keys(fr).sort());
    for (const key of Object.keys(fr) as Array<keyof typeof fr>) expect([key, placeholders(en[key])]).toEqual([key, placeholders(fr[key])]);
  });

  it("chaque refus des routes de l'administration a son texte, et c'est un code du contrat", () => {
    const codes = ["already_in_family", "already_member", "candidate_invalid", "full", "disabled", "guests_disabled",
      "member_parental_refused", "not_found", "owner_must_dissolve", "jellyfin_unavailable"];
    for (const code of codes) {
      expect(Object.keys(FAMILY_ERROR_STATUS)).toContain(`family.${code}`);
      expect(fr).toHaveProperty(`error_${code}`);
    }
  });
});
