/**
 * Octave mobile — ce qu'on peut faire des titres cochés : le moteur le décide (`octave.selection` › `actions`, le même modèle qu'au
 * bureau), le cœur groupé compris (aimer ceux qui ne le sont pas ; s'ils le sont tous, les retirer). La réponse d'avant reste
 * montrée le temps d'une nouvelle : la barre ne cligne pas à chaque case.
 */
import { useEffect, useMemo, useState } from "react";
import type { OctaveBulkLikePlan } from "@tentacle-tv/core/generated/octave/OctaveBulkLikePlan";
import type { OctaveSelectionAction } from "@tentacle-tv/core/generated/octave/OctaveSelectionAction";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { octaveAsk } from "../../gestures/octaveAsk";
import { isLiked, useTrackGestures } from "../../gestures/useTrackGestures";
import { usePagesPlayer } from "../env/pagesPlayer";

export interface SelectionActions {
  actions: readonly OctaveSelectionAction[];
  like: OctaveBulkLikePlan;
}

const NOTHING: SelectionActions = { actions: [], like: { liked: true, keys: [] } };

export function useSelectionActions(tracks: readonly MusicTrack[], canRemove: boolean): SelectionActions {
  const gestures = useTrackGestures();
  const canQueue = usePagesPlayer() !== null;
  const [told, setTold] = useState(NOTHING);
  const facts = useMemo(() => tracks.map((track) => ({ key: track.key, liked: isLiked(track), canLike: gestures.canLike(track) })), [gestures, tracks]);
  const canAddToPlaylist = useMemo(() => tracks.some(gestures.canAddToPlaylist), [gestures, tracks]);
  useEffect(() => {
    if (facts.length === 0) {
      setTold(NOTHING);
      return undefined;
    }
    let shown = true;
    const context = { count: facts.length, canAddToPlaylist, canQueue, inQueue: false, like: { liked: facts.some((one) => one.canLike && !one.liked) }, canRemove };
    // Aucun titre choisi ne s'aime : pas de cœur dans la barre.
    const asked = facts.some((one) => one.canLike) ? context : { ...context, like: null };
    void octaveAsk({ type: "selection", op: "actions", context: asked, tracks: facts }).then((answer) => {
      if (shown && answer?.actions && answer.like) setTold({ actions: answer.actions, like: answer.like });
    });
    return () => { shown = false; };
  }, [canAddToPlaylist, canQueue, canRemove, facts]);
  return told;
}
