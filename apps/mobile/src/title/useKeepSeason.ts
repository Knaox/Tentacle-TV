import { useCallback } from "react";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { openKeepOffline } from "@/offline/keep/keepOfflineStore";

/** « Garder la saison » : la feuille lit ses épisodes elle-même. `null` : ce compte ne garde rien ici. */
export function useKeepSeason(seasonId: string): (() => void) | null {
  const { canKeep } = useOfflineVisibility();
  const keep = useCallback(() => openKeepOffline({ itemId: seasonId }), [seasonId]);
  return canKeep ? keep : null;
}
