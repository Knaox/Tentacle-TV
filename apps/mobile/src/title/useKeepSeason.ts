import { useCallback } from "react";
import { useFicheFace } from "@/components/detail/ficheFace";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openKeepOffline } from "@/offline/keep/keepOfflineStore";

/** « Garder la saison » : la feuille lit ses épisodes elle-même. `null` : ce compte ne garde rien ici. */
export function useKeepSeason(seasonId: string): (() => void) | null {
  const { canKeep } = useOfflineVisibility();
  const offline = useOfflineMode();
  const skin = useFicheFace();
  const keep = useCallback(() => openKeepOffline({ itemId: seasonId, skin }), [seasonId, skin]);
  return canKeep && !offline ? keep : null;
}
