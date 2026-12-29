/**
 * Octave mobile — « Garder hors ligne » / « Retirer de cet appareil » pour UN titre : le moteur dit lequel des deux se propose
 * (`octave.kept › track` : le droit du compte de l'appareil, l'extension, un titre illisible), ou aucun. Un titre déjà gardé
 * peut toujours se retirer. Gardé d'ici, il est retenu pour lui-même.
 */
import { useCallback } from "react";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { useKept } from "../../offline/askKept";
import { useKeepGestures } from "../../offline/useKeepGestures";
import { useKeptMark } from "../../offline/useKeptMusic";

export function useTrackKeep(track: MusicTrack): { state: "keep" | "remove" | "none"; run: () => void } {
  const { data } = useKept<"track">({ what: "track", track: track as unknown as Record<string, unknown> });
  const gestures = useKeepGestures();
  // Ce qui est là se sait tout de suite.
  const state = useKeptMark(track.key) ? "remove" : ((data ?? "none") as "keep" | "remove" | "none");
  const run = useCallback(() => {
    if (state === "remove") void gestures.remove({ track: track.key });
    else if (state === "keep") void gestures.keep([track]);
  }, [gestures, state, track]);
  return { state, run };
}
