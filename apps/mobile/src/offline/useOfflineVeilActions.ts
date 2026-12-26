import { useCallback } from "react";
import { leaveServer, signOut } from "@/session/engineSession";
import { setManualOffline } from "./connectivityStore";
import { useProbeRetry } from "./useProbeRetry";

/**
 * Les gestes communs aux voiles du hors ligne — serveur injoignable, session
 * expirée : réessayer (sonde forcée), se déconnecter (purge locale même sans
 * serveur), changer de serveur — et passer hors ligne à la main, qui ne se
 * quitte qu'à la main (carte « Repasser en ligne »).
 */
export function useOfflineVeilActions() {
  const { isChecking, retry } = useProbeRetry();
  // Hors ligne, le serveur ne répond pas : le moteur ferme quand même la session d'ici.
  const handleLogout = useCallback(() => void signOut(), []);
  const handleChangeServer = useCallback(() => void leaveServer(), []);
  const goOffline = useCallback(() => setManualOffline(true), []);

  return { isChecking, retry, handleLogout, handleChangeServer, goOffline };
}
