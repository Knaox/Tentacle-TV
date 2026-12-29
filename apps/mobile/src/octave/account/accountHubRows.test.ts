import { describe, expect, it } from "vitest";
import { accountProfileRows, type AccountHubInput } from "./accountHubRows";

const base: AccountHubInput = { family: true, canSwitch: true, entry: true, profileSession: false, pin: { shown: true }, online: true };
const rows = (input: Partial<AccountHubInput>) => accountProfileRows({ ...base, ...input });

describe("hub Compte d'Octave — le groupe « Profil »", () => {
  it("session personnelle dans une famille : changer, son code, gérer", () => {
    expect(rows({})).toEqual(["switchProfile", "pin", "manageProfiles"]);
  });

  it("session de PROFIL : changer seulement — ni « Gérer les profils » (geste personnel), ni PIN si la Famille ne le propose pas", () => {
    expect(rows({ profileSession: true, pin: { shown: false } })).toEqual(["switchProfile"]);
  });

  it("un seul profil : pas de « Changer de profil »", () => {
    expect(rows({ canSwitch: false })).toEqual(["pin", "manageProfiles"]);
  });

  it("serveur sans Famille : rien, le PIN absent tant qu'elle n'a pas répondu", () => {
    expect(rows({ family: false, pin: null })).toEqual([]);
  });

  it("la Famille n'a rien à montrer à ce compte : pas de « Gérer les profils »", () => {
    expect(rows({ entry: false })).toEqual(["switchProfile", "pin"]);
  });

  it("hors ligne : pas de « Code PIN », il ne s'enregistrerait pas", () => {
    expect(rows({ online: false, canSwitch: false, family: false })).toEqual([]);
    expect(rows({ online: false })).not.toContain("pin");
  });
});
