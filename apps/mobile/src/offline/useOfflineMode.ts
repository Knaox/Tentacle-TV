import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { useConnectivity } from "./useConnectivity";

/** Au moins un titre complet sur cet appareil, pour ce compte. */
export const useHasLocalContent = (): boolean => useOfflineVisibility().ready > 0;

/**
 * L'application doit-elle montrer sa NAVIGATION LOCALE (catalogue de
 * l'appareil, onglets réduits) ?
 *
 * Oui en mode manuel — l'utilisateur l'a demandé —, et en hors ligne
 * automatique QUELLE QUE SOIT la cause, même sans titre : plus aucun voile
 * (retour de Damien, 2026-10-06) — le message temporaire dit le cas, l'état
 * vide du catalogue le redit.
 */
export function useOfflineMode(): boolean {
  const { state } = useConnectivity();
  return state === "offline-manual" || state === "offline-auto";
}
