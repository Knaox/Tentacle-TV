import { describe, expect, it } from "vitest";
import { pairingBackAction } from "./screenBack";

describe("Retour sur une étape du jumelage", () => {
  it("recule d'une étape, jusqu'au QR code", () => {
    expect(pairingBackAction("manualServer")).toBe("toCode");
    expect(pairingBackAction("manualLogin")).toBe("toServer");
    expect(pairingBackAction("manualCode")).toBe("toLogin");
  });

  it("ajouter un compte depuis « Qui regarde ? » : la saisie du serveur y ramène", () => {
    expect(pairingBackAction("manualServer", true)).toBe("toProfiles");
    expect(pairingBackAction("manualLogin", true)).toBe("toServer");
  });

  it("le QR code, premier écran, et le succès n'ont pas de couche : la plateforme quitte", () => {
    expect(pairingBackAction("relayCode")).toBeNull();
    expect(pairingBackAction("success")).toBeNull();
  });
});
