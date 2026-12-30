import { describe, expect, it } from "vitest";
import { PAIRING_GUARDED_KEYS, loginErrorReclaim, pairingEntryKey } from "./pairingFocus";

describe("entrée d'une étape du jumelage", () => {
  it("les écrans du code entrent par « Nouveau code », dans tous leurs états", () => {
    expect(pairingEntryKey({ kind: "relayCode" })).toBe("pairing:regenerate");
    expect(pairingEntryKey({ kind: "serverCode" })).toBe("pairing:regenerate");
  });

  it("un formulaire vide entre par son premier champ, rempli par le bouton qui l'envoie", () => {
    expect(pairingEntryKey({ kind: "manualServer" })).toBe("pairing:url");
    expect(pairingEntryKey({ kind: "manualServer", filled: true })).toBe("pairing:check");
    expect(pairingEntryKey({ kind: "manualLogin", error: null })).toBe("pairing:username");
    expect(pairingEntryKey({ kind: "manualLogin", filled: true, error: null })).toBe("pairing:signIn");
  });

  it("un refus de connexion rend le focus au mot de passe", () => {
    expect(pairingEntryKey({ kind: "manualLogin", error: { reason: "invalid" } })).toBe("pairing:password");
    expect(pairingEntryKey({ kind: "manualLogin", filled: true, error: { reason: "invalid" } })).toBe("pairing:password");
  });

  it("le succès attend « Continuer »", () => {
    expect(pairingEntryKey({ kind: "success" })).toBe("pairing:continue");
  });

  it("chaque entrée atteinte par un OK est gardée du clic fantôme ; les champs de l'identifiant ouvrent un clavier, pas une étape", () => {
    for (const kind of ["relayCode", "serverCode", "manualServer", "success"] as const) expect(PAIRING_GUARDED_KEYS).toContain(pairingEntryKey({ kind }));
    expect(PAIRING_GUARDED_KEYS).toContain(pairingEntryKey({ kind: "manualLogin", filled: true }));
  });
});

describe("refus de connexion", () => {
  it("l'identifiant qui reprend le focus le rend au mot de passe ; rien d'autre", () => {
    expect(loginErrorReclaim("pairing:username")).toBe("pairing:password");
    expect(loginErrorReclaim("pairing:password")).toBeNull();
    expect(loginErrorReclaim("pairing:signIn")).toBeNull();
  });
});
