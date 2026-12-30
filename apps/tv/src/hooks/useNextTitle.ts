import { useEpisodeNavigation, useMediaItem, useUserId } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { eveningAround } from "../lib/evening";

/**
 * Ce qui suit et ce qui précède le titre qu'on regarde. Dans une SOIRÉE
 * (« Lancer la soirée »), le titre d'après — un film, ou l'épisode qu'une série
 * attend — passe avant l'épisode suivant ; hors d'elle, ou à son dernier titre,
 * les épisodes de la série, comme toujours.
 */
export function useNextTitle(item: MediaItem | undefined): { nextEpisode: MediaItem | null; previousEpisode: MediaItem | null } {
  const userId = useUserId();
  const episodes = useEpisodeNavigation(item);
  const { next, previous } = eveningAround(userId, item?.Id);
  const { data: nextTitle } = useMediaItem(next?.itemId);
  const { data: previousTitle } = useMediaItem(previous?.itemId);
  return {
    nextEpisode: next ? nextTitle ?? null : episodes.nextEpisode,
    previousEpisode: previous ? previousTitle ?? null : episodes.previousEpisode,
  };
}
