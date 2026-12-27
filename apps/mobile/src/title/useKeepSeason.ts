import { useCallback } from "react";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openKeepOffline } from "@/offline/keep/keepOfflineStore";

/** « Garder la saison » : la feuille lit ses épisodes elle-même. `null` : ce compte ne garde rien ici. */
export function useKeepSeason(seasonId: string): (() => void) | null {
  const { canKeep } = useOfflineVisibility();
  const offline = useOfflineMode();
  const keep = useCallback(() => openKeepOffline({ itemId: seasonId }), [seasonId]);
  return canKeep && !offline ? keep : null;
}
