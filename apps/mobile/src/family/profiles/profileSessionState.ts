import { useCallback, useSyncExternalStore } from "react";
import { useAppStorage } from "@/providers/AppStorageContext";
import { readAccountUserId, readActiveProfile, subscribeProfileSession, type ActiveProfile } from "./profileSessionCore";

/**
 * La SESSION DE PROFIL du mobile (serveur 1.31.1, `family.mobileProfiles`) —
 * l'app ouverte au nom d'un autre profil de la famille que le compte qui s'y
 * est connecté, exactement comme le bureau : mêmes clés, que le moteur écrit. La réserve du compte (`tentacle_account_session`) est
 * un secret : `RNStorageAdapter` la range au trousseau.
 *
 * Une session de profil REGARDE : le serveur lui refuse le push, « garder hors
 * ligne », le jumelage d'une TV, la gestion du compte et les gestes personnels
 * de la Famille ; l'interface les tait (`useActiveProfile`).
 */

/** Le profil actif, réactif ; null en session personnelle. */
export function useActiveProfile(): ActiveProfile | null {
  const storage = useAppStorage();
  const read = useCallback(() => readActiveProfile(storage), [storage]);
  return useSyncExternalStore(subscribeProfileSession, read, read);
}

/** Le compte, réactif. */
export function useAccountUserId(): string | null {
  const storage = useAppStorage();
  const read = useCallback(() => readAccountUserId(storage), [storage]);
  return useSyncExternalStore(subscribeProfileSession, read, read);
}
