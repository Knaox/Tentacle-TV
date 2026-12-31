/**
 * Octave mobile — lire une ambiance D'UN GESTE (bouton Lecture de sa carte) :
 * sa page demandée au moteur, la même question qu'elle (l'ouvrir ensuite est
 * immédiat), lue depuis le début.
 */

import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { useCorePrefetch } from "@tentacle-tv/api-client";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { entityIntent } from "../entity/entityPage";
import { usePagesPlayer } from "./pagesPlayer";
import { playFrom } from "./playFrom";

export function useMoodPlay(): (moodId: string) => Promise<void> {
  const { i18n } = useTranslation();
  const player = usePagesPlayer();
  const ahead = useCorePrefetch();
  return useCallback(
    async (moodId: string) => {
      const page = await ahead(entityIntent("mood", moodId, i18n.language));
      if (page && page.tracks.length > 0) playFrom(player, page.tracks as unknown as MusicTrack[], 0, page.contextId);
    },
    [ahead, i18n.language, player],
  );
}
