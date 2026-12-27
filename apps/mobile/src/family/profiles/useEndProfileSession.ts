import { useCallback } from "react";
import { useRouter } from "expo-router";
import { askFamily } from "../askFamily";

/**
 * Mettre fin à la séance de PROFIL que le serveur refuse (désactivé, hors de ses heures — `accountAccess/`) : le compte
 * reprend en coulisse, puis « Qui regarde ? » s'impose — jamais le compte sans son code, jamais une déconnexion. Rend faux
 * hors d'une telle séance.
 */
export function useEndProfileSession(): (reason: string) => Promise<boolean> {
  const router = useRouter();
  return useCallback(async () => {
    const answer = await askFamily({ domain: "family", type: "whoEndProfile" });
    if (!answer.ok || !answer.data) return false;
    router.replace("/(tabs)" as never);
    return true;
  }, [router]);
}
