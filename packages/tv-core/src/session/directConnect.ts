import type { PasswordPairingError } from "./passwordPairing";

/**
 * La CONNEXION DIRECTE à un Jellyfin, vue d'un téléviseur — ce qui se décide sans interface. Module pur : ce qu'est une
 * adresse, la version acceptée, Quick Connect et la session sont au moteur (`connect/*`, `session/*`) ; ici, la marque
 * d'une session directe, et la phrase d'un refus.
 */

/** La marque d'une session directe, écrite par le moteur avec le jeton et le compte (`session/store.rs`). */
export const DIRECT_SESSION_KEY = "tentacle_direct_session";

/**
 * Les comptes Jellyfin que l'appareil retient sans serveur Tentacle, écrits par le moteur : noms, photos, essais de code
 * PIN — ni jeton (au coffre) ni code en clair. Et la dernière composition lue de leur famille. Comme les profils retenus
 * d'un jumelage, ils survivent à un changement de profil et partent au DÉJUMELAGE.
 */
export const DEVICE_ACCOUNTS_KEY = "tentacle_device_accounts";
export const DIRECT_FAMILY_CACHE_KEY = "tentacle_direct_family";

export interface DirectSessionMark {
  /** L'adresse du Jellyfin. */
  baseUrl: string;
  /** L'identité d'appareil présentée à Jellyfin par cette session : le jeton y est lié. */
  deviceId: string | null;
}

/** Lit la marque d'une session directe ; `null` si elle manque ou ne se lit pas. */
export function parseDirectSession(raw: string | null): DirectSessionMark | null {
  if (!raw) return null;
  try {
    const mark = JSON.parse(raw) as { baseUrl?: unknown; deviceId?: unknown } | null;
    if (typeof mark?.baseUrl !== "string" || !mark.baseUrl) return null;
    return { baseUrl: mark.baseUrl, deviceId: typeof mark.deviceId === "string" && mark.deviceId ? mark.deviceId : null };
  } catch {
    return null;
  }
}

/** Le refus du moteur à la connexion directe, dans les mots de l'écran des identifiants. */
export function directLoginError(code: string): PasswordPairingError {
  switch (code) {
    case "invalid_credentials":
      return "invalidCredentials";
    case "account_refused":
      return "accountRefused";
    case "jellyfin_unavailable":
      return "jellyfinUnreachable";
    case "timeout":
      return "connectionTimeout";
    case "unreachable":
    case "tls":
    case "transport":
      return "cannotReachServer";
    default:
      return "serverError";
  }
}

/** Pourquoi aucune adresse n'a été retenue (`connect/identify`), dans les mots de l'écran du serveur (espace `auth`). */
export type DirectServerErrorKey = "invalidUrl" | "connectionTimeout" | "apiNotFound" | "cannotReachServer" | "serverNotFoundRetry";

export function directServerError(outcome: { refused: string } | { tried: readonly { cause: string | null }[] }): DirectServerErrorKey {
  if ("refused" in outcome) return outcome.refused === "invalid_url" ? "invalidUrl" : "serverNotFoundRetry";
  const causes = outcome.tried.map(({ cause }) => cause);
  // Quelqu'un répond, mais ce n'est pas un Jellyfin utilisable : le dire avant une adresse muette.
  if (causes.some((cause) => cause === "not_jellyfin" || cause === "http_status")) return "apiNotFound";
  if (causes.length > 0 && causes.every((cause) => cause === "timeout")) return "connectionTimeout";
  return "cannotReachServer";
}
