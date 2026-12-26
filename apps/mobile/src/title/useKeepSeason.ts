import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { askCore, readyCoreDoor } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { toast } from "@/kit/shell";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openKeepOffline } from "@/offline/keep/keepOfflineStore";

/** « Garder la saison » : ses épisodes se lisent à l'appui, puis le dialogue s'ouvre. `null` : ce compte ne garde rien ici. */
export function useKeepSeason(seriesId: string, seasonId: string, seriesName: string): (() => void) | null {
  const { t } = useTranslation("titleMobile");
  const { canKeep } = useOfflineVisibility();
  const offline = useOfflineMode();
  const keep = useCallback(() => {
    const door = readyCoreDoor();
    if (!door) return;
    void askCore(door, { domain: "library", type: "seasonEpisodes", seriesId, seasonId, detail: "full" }).then((answer) => {
      if (answer.ok) openKeepOffline({ mode: "season", items: answer.data as unknown as MediaItem[], title: seriesName });
      else toast({ text: t("loadFailed"), icon: "warning_circle-bold" });
    });
  }, [seriesId, seasonId, seriesName, t]);
  return canKeep && !offline ? keep : null;
}
