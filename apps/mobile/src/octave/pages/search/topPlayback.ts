/**
 * Octave mobile — « Lecture » du MEILLEUR RÉSULTAT : le moteur dit quoi (`top.plays`). Un album ou une playlist, sa page depuis le
 * début (la même question qu'elle : l'ouvrir ensuite est immédiat) ; un titre ou un artiste, les titres d'à côté.
 */
import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { useCorePrefetch } from "@tentacle-tv/api-client";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { entityIntent } from "../entity/entityPage";
import { usePagesPlayer } from "../env/pagesPlayer";
import { playFrom, playTrack } from "../env/playFrom";
import type { SearchPage } from "./searchPage";

export function useTopPlayback({ top, tracks }: Pick<SearchPage, "top" | "tracks">): () => void {
  const { i18n } = useTranslation("music");
  const player = usePagesPlayer();
  const ahead = useCorePrefetch();
  return useCallback(() => {
    if (!top) return;
    const { plays, contextId } = top;
    if (!plays) return top.kind === "track" ? playTrack(player, tracks, 0, contextId) : playFrom(player, tracks, 0, contextId);
    void ahead(entityIntent(plays.kind, plays.id, i18n.language)).then((page) => {
      if (page && page.tracks.length > 0) playFrom(player, page.tracks as unknown as MusicTrack[], 0, page.contextId);
    });
  }, [ahead, i18n.language, player, top, tracks]);
}
