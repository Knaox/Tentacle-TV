import type { JellyfinClient, StorageAdapter } from "@tentacle-tv/api-client";
import { DIRECT_SESSION_KEY, parseDirectSession, type DirectSessionMark } from "@tentacle-tv/tv-core";

/**
 * La session DIRECTE de la TV — un Jellyfin, sans serveur Tentacle, avec le jeton de l'UTILISATEUR. C'est le moteur qui
 * l'ouvre et l'écrit (`tentacle_token`, `tentacle_user`, la marque `tentacle_direct_session`) ; ici, le client Jellyfin de
 * l'app en suit la marque : il parle à Jellyfin lui-même (plus de `/api/jellyfin`), sous l'identité d'appareil que le
 * moteur a présentée — le jeton y est lié.
 */

/** La marque d'une session directe, s'il y en a une. */
export function directMarkOf(storage: Pick<StorageAdapter, "getItem">): DirectSessionMark | null {
  return parseDirectSession(storage.getItem(DIRECT_SESSION_KEY));
}

/** Branche le client sur le Jellyfin de la session directe ; `false` sans session directe. */
export function applyDirectSession(client: JellyfinClient, storage: Pick<StorageAdapter, "getItem">): boolean {
  const mark = directMarkOf(storage);
  if (!mark) return false;
  client.setBaseUrl(mark.baseUrl);
  if (mark.deviceId) client.adoptJellyfinDeviceId(mark.deviceId);
  const token = storage.getItem("tentacle_token");
  if (token) client.setAccessToken(token);
  return true;
}
