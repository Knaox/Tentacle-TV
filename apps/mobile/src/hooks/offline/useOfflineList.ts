import { useMemo } from "react";
import { useQuery } from "@tanstack/react-query";
import { offlineDiskInfo, readOfflineEntries } from "@/offline/engineApi";
import { LOCAL_QUERY } from "./localQuery";
import { useOfflineVisibility } from "./useOfflineVisibility";

export const OFFLINE_LIST_QUERY_KEY = "offline-list";
export const OFFLINE_STATE_QUERY_KEY = "offline-state";
export const OFFLINE_DISK_QUERY_KEY = "offline-disk";

/**
 * Les listes locales, par TanStack Query : mêmes clés pour tous les écrans,
 * invalidées par `OfflineEventsBinding` à chaque évènement du moteur.
 * `LOCAL_QUERY` est OBLIGATOIRE : ces requêtes interrogent le moteur, pas le réseau —
 * sans lui, hors ligne, elles resteraient en pause pour toujours.
 */
export function useOfflineList(userId: string | null) {
  return useQuery({
    queryKey: [OFFLINE_LIST_QUERY_KEY, userId],
    queryFn: () => readOfflineEntries(userId as string),
    enabled: userId !== null,
    staleTime: 5_000,
    ...LOCAL_QUERY,
  });
}

export function useDiskInfo() {
  return useQuery({
    queryKey: [OFFLINE_DISK_QUERY_KEY],
    queryFn: () => offlineDiskInfo(),
    staleTime: 5_000,
    ...LOCAL_QUERY,
  });
}

export interface OfflineActivity {
  /** Transferts en file ou en cours. */
  active: number;
  /** Titres prêts. */
  ready: number;
  total: number;
}

/** Ce que l'icône d'en-tête et la section du profil résument. */
export function useOfflineActivity(): OfflineActivity {
  const { active, ready } = useOfflineVisibility();
  return useMemo(() => ({ active, ready, total: active + ready }), [active, ready]);
}
