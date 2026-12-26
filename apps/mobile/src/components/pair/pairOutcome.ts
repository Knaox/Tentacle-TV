/** Ce qu'est devenu le code d'une TV, en mots ; `null` : elle est jumelée. Module PUR. */
import type { PairTvOutcome } from "@tentacle-tv/core/generated/PairTvOutcome";

type Translate = (key: string, values?: Record<string, string | number>) => string;

export function pairOutcomeText(outcome: PairTvOutcome, t: Translate): string | null {
  switch (outcome.kind) {
    case "paired":
      return null;
    case "badCode":
    case "invalidCode":
      return t("pairing:codeInvalid");
    // Jellyfin refuse ce COMPTE (désactivé, trop d'appareils) : la phrase est celle de la connexion.
    case "refused":
      return t(`accountAccess:refusals.${outcome.code}`, { count: outcome.maxSessions ?? 1 });
    case "noAddress":
      return t("pairing:pairingUnavailable");
    case "relayFailed":
      return t("pairing:relayError");
  }
}

/** Ce que le champ garde de ce qu'on tape ou colle : des capitales et des chiffres, pas plus que le code n'en a. */
export function codeSigns(text: string, length: number): string {
  return text.toUpperCase().replace(/[^A-Z0-9]/g, "").slice(0, length);
}
