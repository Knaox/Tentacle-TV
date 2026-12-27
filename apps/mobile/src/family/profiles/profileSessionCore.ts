import { profileMarkerIn, type ActiveProfile, type KeyValueStore } from "@tentacle-tv/shared";
import { subscribeStoredUser } from "../../auth/storedUser";

/**
 * Le cœur PUR de la session de profil du mobile (sans React ni React Native :
 * testé sous vitest) — voir `profileSessionState.ts`.
 */

/** Abonnement à la session : le moteur dit chaque bascule par la relecture du compte (`engineSession.ts`). */
export const subscribeProfileSession = subscribeStoredUser;

let lastKey: string | null = null;
let lastProfile: ActiveProfile | null = null;

/** Le profil actif d'après le stockage, ou null (session personnelle). Stable tant que rien ne change. */
export function readActiveProfile(storage: Pick<KeyValueStore, "getItem">): ActiveProfile | null {
  const key = `${storage.getItem("tentacle_profile_session") ?? ""}\u0000${storage.getItem("tentacle_user") ?? ""}`;
  if (key === lastKey) return lastProfile;
  lastKey = key;
  lastProfile = profileMarkerIn(storage).profile;
  return lastProfile;
}
