import { useCallback } from "react";
import { useRouter } from "expo-router";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { endMobileProfileSession } from "./switchSession";
import { PROFILE_GESTURES } from "./useCommitPick";

/**
 * Mettre fin à la session de PROFIL de l'appareil (un profil que le serveur
 * refuse : compte désactivé, hors de ses heures — `accountAccess/`) : retour en
 * coulisse à la session personnelle, l'app repart à l'accueil, puis « Qui
 * regarde ? » exigé — jamais le compte ouvert sans son code, jamais une
 * déconnexion. Rend faux hors d'une session de profil (l'appelant fait comme avant).
 */
export function useEndProfileSession(): (reason: string) => Promise<boolean> {
  const { storage } = useTentacleConfig();
  const router = useRouter();
  return useCallback(async (reason: string) => {
    if (!(await endMobileProfileSession({ storage, session: PROFILE_GESTURES }, reason))) return false;
    router.replace("/(tabs)" as never);
    return true;
  }, [storage, router]);
}
