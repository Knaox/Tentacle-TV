import { useGroupPlaybackHandlers, useWatchTogetherOrIdle } from "@tentacle-tv/api-client";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import type { MediaItem } from "@tentacle-tv/shared";

export interface RoomStart {
  /** Une salle est ouverte sur ce lecteur. */
  active: boolean;
  /** Sa position n'est pas encore connue : ne pas ouvrir le titre. */
  hold: boolean;
  /** Où commencer, si la salle joue déjà ce titre ; sinon la reprise du compte. */
  startSeconds: number | null;
  /** La position que ce lecteur annonce en lançant un titre pour la salle. */
  claimSeconds: number | undefined;
  next: () => void;
  previous: () => void;
}

/** Ce que la séance commune lit d'un voisin : son identifiant. */
const neighbour = (itemId: string | undefined) => (itemId ? ({ Id: itemId } as MediaItem) : undefined);

/**
 * Avant d'ouvrir un titre dans une salle de « Regarder ensemble » : où elle en est. La salle est encore tenue par le
 * TypeScript de l'app (`api-client/watchTogether`) ; ce qu'elle impose au lecteur passe par ici et par `useRoom`.
 */
export function useRoomStart(itemId: string, item: PlaybackWatchItem | null, own: { next: () => void; previous: () => void }): RoomStart {
  const { room, isInGroup } = useWatchTogetherOrIdle();
  const joins = isInGroup && room?.itemId === itemId;
  const here = item?.itemId === itemId ? item : null;
  const handlers = useGroupPlaybackHandlers({
    itemId,
    itemReady: here !== null,
    resumePositionSeconds: here?.resumeSeconds ?? undefined,
    nextEpisode: neighbour(here?.nextEpisode?.itemId),
    previousEpisode: neighbour(here?.previousEpisode?.itemId),
    handleNextEpisode: own.next,
    handlePreviousEpisode: own.previous,
    // L'instant part avec l'ouverture, pas après elle.
    setStartTicks: () => undefined,
  });
  const seconds = handlers.groupStartPositionSeconds;
  return {
    active: handlers.groupActive,
    hold: joins && seconds === undefined,
    startSeconds: joins ? seconds ?? null : null,
    claimSeconds: seconds,
    next: handlers.handleNextEpisode,
    previous: handlers.handlePreviousEpisode,
  };
}
