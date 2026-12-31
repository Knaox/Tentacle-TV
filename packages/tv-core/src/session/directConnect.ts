import { TV_PAIRING_TOKEN_KEY } from "./tvProfileKeys";
import type { SessionStorage } from "./unpairJournal";

/**
 * La CONNEXION DIRECTE à un Jellyfin, vue d'un téléviseur — les clés que le moteur écrit, et l'écran où cet état mène.
 * Tout ce qui juge est au moteur (`connect/*`, `session/*`, `accounts/direct*`, `family/who*`) : ce qu'est une adresse, la
 * phrase d'un refus, qui s'ouvre seul, le code PIN. Module pur.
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

/**
 * Cette TV vit-elle SANS serveur Tentacle ?
 * - `session` : un compte Jellyfin y est ouvert (ou l'était à l'arrêt de l'app : rien n'est prouvé tant que le moteur n'a
 *   pas dit s'il se reprend) ;
 * - `choosing` : des comptes y sont retenus, aucun n'est ouvert — « Qui regarde ? » ;
 * - `null` : non. Un jumelage l'emporte toujours, même si des comptes traînent d'avant lui.
 */
export type DirectDeviceMode = "session" | "choosing";

export function directDeviceMode(storage: Pick<SessionStorage, "getItem">): DirectDeviceMode | null {
  if (storage.getItem(TV_PAIRING_TOKEN_KEY)) return null;
  const token = storage.getItem("tentacle_token");
  if (token) return parseDirectSession(storage.getItem(DIRECT_SESSION_KEY)) ? "session" : null;
  return storage.getItem(DEVICE_ACCOUNTS_KEY) ? "choosing" : null;
}

/** Ce que le moteur répond à l'ouverture (`family/whoOpening`). */
export interface DirectOpeningAnswer {
  known: boolean;
  asks: boolean;
}

/**
 * Où mène l'ouverture de l'app, une fois la réponse du moteur connue. Aucune règle de code ou de compte ici, seulement ce
 * que l'écran en fait — et du côté sûr : sans réponse, rien ne s'ouvre au nom de personne.
 * - la question se pose : la rangée ;
 * - elle ne se pose pas, et la session relue tient : l'accueil ;
 * - elle ne se pose pas, mais aucun compte n'est ouvert (l'app tuée sur le choix) : la rangée, où son code sera exigé.
 */
export function directOpeningStep(answer: DirectOpeningAnswer | null, sessionOpen: boolean): "failed" | "picker" | "home" {
  if (!answer?.known) return "failed";
  return !answer.asks && sessionOpen ? "home" : "picker";
}
