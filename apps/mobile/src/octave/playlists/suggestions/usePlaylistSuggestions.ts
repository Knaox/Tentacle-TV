/**
 * Octave mobile — la rubrique « Suggestions pour la suite » d'une playlist (S1205), telle que le MOTEUR la dit
 * (`octave.pageSuggestions`) : les titres que la file lira après la playlist, ou ceux que la page a demandés. Il les demande
 * au serveur une fois, quand la rubrique approche de l'écran (`reveal`), et la file de cette playlist les prend d'elle-même.
 */

import { useCallback, useEffect, useMemo, useState } from "react";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { PageSuggestionsTold } from "@tentacle-tv/core/generated/octave/PageSuggestionsTold";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { usePagesPlayer } from "../../pages";
import { usePagesPlayerSelector } from "../../pages/env/pagesPlayer";
import { useContinuousOn } from "../../player/useContinuousOn";

/** Toucher le titre `key` de la rubrique : il joue, la suite continue. */
export function usePlaySuggestion(playlistId: string, playlistTracks: readonly MusicTrack[]): (key: string) => void {
  const player = usePagesPlayer();
  return useCallback((key) => player?.playSuggestion(playlistId, key, playlistTracks), [player, playlistId, playlistTracks]);
}

export interface PlaylistRubricState {
  /** Les titres de la rubrique ; `null` : pas de rubrique. */
  tracks: readonly MusicTrack[] | null;
  currentKey: string | null;
  loading: boolean;
  /** La rubrique approche de l'écran : la demande peut partir. */
  reveal: () => void;
}

const NONE: PageSuggestionsTold = { tracks: [], currentKey: null, fromQueue: false, loading: false };

export function usePlaylistRubric(playlistId: string, playlistTracks: readonly MusicTrack[]): PlaylistRubricState {
  const enabled = useContinuousOn();
  const [near, setNear] = useState(false);
  const reveal = useCallback(() => setNear(true), []);
  const [told, setTold] = useState(NONE);
  const keys = useMemo(() => playlistTracks.map((track) => track.key), [playlistTracks]);
  // Ce qui joue change la rubrique (la file de cette playlist, le titre en cours) ; son lot aussi, dit par évènement.
  const playing = usePagesPlayerSelector((view) => `${view.contextId}|${view.snapshot.current?.key}|${view.repeat}`);

  useEffect(() => {
    if (!enabled || keys.length === 0) {
      setTold(NONE);
      return undefined;
    }
    let shown = true;
    let off: (() => void) | undefined;
    const read = async () => {
      const door = await whenCoreDoorSettled();
      const answer = door && (await askCore(door, { domain: "octave", type: "pageSuggestions", playlistId, keys, near }));
      if (shown && answer?.ok) setTold(answer.data);
    };
    void whenCoreDoorSettled().then((door) => {
      if (!shown || !door) return;
      off = door.subscribe((event) => {
        if (event.domain === "octave" && event.type === "pageSuggestionsChanged" && event.playlistId === playlistId) void read();
      });
      void read();
    });
    return () => {
      shown = false;
      off?.();
    };
  }, [enabled, keys, near, playing, playlistId]);

  const has = told.tracks.length > 0 || told.loading;
  return { tracks: has ? (told.tracks as unknown as readonly MusicTrack[]) : null, currentKey: told.currentKey, loading: told.loading && told.tracks.length === 0, reveal };
}
