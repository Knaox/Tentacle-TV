/**
 * Octave mobile — une courte liste de titres DANS une page qui défile déjà (accueil, recherche « Tout », artiste). Toucher une
 * rangée lit la liste depuis elle, avec son contexte (`search:<requête>`, `artist:<id>`…).
 */
import { memo, useCallback } from "react";
import { View } from "react-native";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { usePlayabilityProbe } from "@tentacle-tv/api-client";
import { useOctavePagesProvider } from "../env/pagesEnv";
import { usePagesCurrentKey, usePagesPlayer } from "../env/pagesPlayer";
import { playRow } from "../env/playFrom";
import { TrackRow } from "./TrackRow";

interface TrackListProps {
  tracks: readonly MusicTrack[];
  /** La file jouée, si elle dépasse ce qui est montré (titres phares repliés). */
  queue?: readonly MusicTrack[];
  contextId: string;
  hide?: { album?: boolean; artist?: boolean };
}

export const TrackList = memo(function TrackList({ tracks, queue, contextId, hide }: TrackListProps) {
  const player = usePagesPlayer();
  const current = usePagesCurrentKey();
  const list = queue ?? tracks;
  // Les titres pas encore sus : sondés à l'affichage, l'état arrive sur place.
  usePlayabilityProbe(useOctavePagesProvider(), tracks);
  const play = useCallback((index: number) => playRow(player, list, index, contextId), [contextId, list, player]);
  return (
    <View>
      {tracks.map((track, i) => <TrackRow key={track.key} track={track} index={i} list={list} contextId={contextId} playing={current === track.key} onPlay={play} hide={hide} />)}
    </View>
  );
});
