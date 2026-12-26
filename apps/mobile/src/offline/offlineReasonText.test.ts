import { describe, expect, it } from "vitest";
import { i18n, initI18n } from "@tentacle-tv/shared";
import type { OfflineReason } from "@tentacle-tv/offline-core";
import { offlineReasonCopy } from "./offlineReasonText";

initI18n({ lng: "fr" });

const words = (reason: OfflineReason, jellyfinAlone: boolean) => {
  const { titleKey, hintKey } = offlineReasonCopy({ reason, jellyfinAlone });
  return `${i18n.t(titleKey)}. ${i18n.t(hintKey)}`;
};

describe("les mots d'une panne", () => {
  it("connexion directe : aucune cause ne cite un serveur Tentacle", () => {
    for (const reason of ["backend", "jellyfin", "timeout", null] as const) {
      expect(words(reason, true)).toMatch(/Jellyfin/);
      expect(words(reason, true)).not.toMatch(/Tentacle/);
    }
  });

  it("l'appareil sans réseau se dit pareil partout", () => {
    expect(words("network", true)).toBe(words("network", false));
  });

  it("par un serveur Tentacle, c'est lui qu'on nomme quand il se tait", () => {
    expect(words("backend", false)).toMatch(/Tentacle/);
    expect(words(null, false)).toBe(words("backend", false));
  });
});
