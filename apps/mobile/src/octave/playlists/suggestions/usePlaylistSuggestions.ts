/**
 * Octave mobile — la rubrique « Suggestions pour la suite » d'une playlist (S1205), branchée : la règle est partagée
 * (`@tentacle-tv/shared/octave` › `playlistSuggestions.ts`), ces crochets lui donnent la file, la porte de la lecture
 * continue et les suggestions de la page.
 *
 * - `usePlaylistSuggestionGestures` (l'écran, sans s'abonner à la file) : la forme de file de chaque lancement depuis
 *   la page — ses suggestions partent au bout — et le toucher d'un titre de la rubrique.
 * - `usePlaylistRubric` (la rubrique seule, qui suit la file) : une demande, seulement quand la rubrique va être vue
 *   (`reveal`) et si la file ne vient pas déjà de cette playlist avec ses suggestions ; gardée toute la séance (React
 *   Query, jamais périmée). Arrivées pendant que la file de cette playlist joue sans suggestions : elles y entrent.
 */

import { useCallback, useEffect, useMemo, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { fetchMusicSuggestions } from "@tentacle-tv/api-client";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import {
  adoptIntoPlayer,
  adoptPageSuggestions,
  pageNeedsOwnSuggestions,
  pageSuggestionAsk,
  playlistRubric,
  queueActions,
  queuedSuggestion,
  rubricAllowed,
  startAtSuggestion,
  type PlaylistRubric,
} from "@tentacle-tv/shared/octave";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { usePagesPlayer } from "../../pages";
import { usePagesPlayerSelector } from "../../pages/env/pagesPlayer";
import { playFrom, type QueueShape } from "../../pages/env/playFrom";
import { useContinuousOn } from "../../player/useContinuousGate";

type PageSuggestions = MusicTrack[] | null;

/** La clé de séance des suggestions d'une page (par serveur). */
function usePageSuggestionsKey(playlistId: string) {
  const { serverUrl } = useServerUrl();
  return useMemo(() => ["octave", "playlistSuggestions", serverUrl, playlistId] as const, [playlistId, serverUrl]);
}

export interface PlaylistSuggestionGestures {
  /** À passer à chaque lancement de la playlist depuis la page (Lecture, Aléatoire, rangée). */
  shape: QueueShape;
  /** Toucher le titre `key` de la rubrique : il joue, la suite continue. */
  playSuggestion: (key: string) => void;
}

export function usePlaylistSuggestionGestures(playlistId: string, playlistTracks: readonly MusicTrack[]): PlaylistSuggestionGestures {
  const contextId = `playlist:${playlistId}`;
  const player = usePagesPlayer();
  const enabled = useContinuousOn();
  const qc = useQueryClient();
  const queryKey = usePageSuggestionsKey(playlistId);

  // Lu au moment du geste (le cache de la séance), jamais une valeur figée d'un rendu d'avant.
  const shape = useCallback<QueueShape>(
    (q) => adoptPageSuggestions(q, contextId, qc.getQueryData<PageSuggestions>(queryKey), enabled),
    [contextId, enabled, qc, queryKey],
  );

  const playSuggestion = useCallback(
    (key: string) => {
      if (!player) return;
      const now = player.snapshot.get().queue;
      const queued = queuedSuggestion(now, contextId, key);
      if (queued) {
        if (now.items[now.cursor] === queued) player.togglePlay();
        else queueActions.jumpTo(player, queued.uid);
        return;
      }
      const tracks = qc.getQueryData<PageSuggestions>(queryKey) ?? [];
      playFrom(player, playlistTracks, 0, contextId, (q) => startAtSuggestion(q, contextId, tracks, key, enabled));
    },
    [contextId, enabled, player, playlistTracks, qc, queryKey],
  );

  return { shape, playSuggestion };
}

export interface PlaylistRubricState {
  /** Ce que la rubrique montre ; `null` : pas de rubrique. */
  rubric: PlaylistRubric | null;
  /** La rubrique approche de l'écran : la demande de la page peut partir. */
  reveal: () => void;
}

export function usePlaylistRubric(playlistId: string, playlistTracks: readonly MusicTrack[]): PlaylistRubricState {
  const contextId = `playlist:${playlistId}`;
  const player = usePagesPlayer();
  const queue = usePagesPlayerSelector((s) => s.queue, null);
  const enabled = useContinuousOn();
  const queryKey = usePageSuggestionsKey(playlistId);
  const [revealed, setRevealed] = useState(false);
  const reveal = useCallback(() => setRevealed(true), []);
  const allowed = queue !== null && rubricAllowed(queue, enabled);
  const needed = queue === null || pageNeedsOwnSuggestions(queue, contextId);

  const page = useQuery({
    queryKey,
    queryFn: (): Promise<PageSuggestions> => fetchMusicSuggestions(pageSuggestionAsk(playlistId, playlistTracks)),
    enabled: revealed && allowed && needed && playlistTracks.length > 0,
    staleTime: Infinity,
    gcTime: Infinity,
    retry: false,
  });
  const pageTracks = page.data;

  // Arrivées pendant que cette playlist joue sans suggestions : elles entrent dans la file (une seule vérité).
  useEffect(() => {
    if (player && pageTracks) adoptIntoPlayer(player, contextId, pageTracks, enabled);
  }, [contextId, enabled, pageTracks, player, queue?.contextId, queue?.repeat]);

  // En attente (`undefined`) tant que la demande n'a pas répondu : la place se voit, sous l'écran, avant d'y arriver.
  const rubric = useMemo(
    () => (!queue || playlistTracks.length === 0 ? null : playlistRubric({ queue, contextId, enabled, pageTracks })),
    [contextId, enabled, pageTracks, playlistTracks.length, queue],
  );
  return { rubric, reveal };
}
