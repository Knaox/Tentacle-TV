import { useEffect } from "react";
import { useReducedMotion, useSharedValue, type SharedValue } from "react-native-reanimated";
import { previewZoneWatchingMs } from "@tentacle-tv/tv-core";
import { HERO_STAGE_KEY, useStageShown, useStageSurface } from "../cards/trailerPreviewPort";
import { motionTo } from "../motion/motion";

/**
 * La bande-annonce du titre se joue derrière la scène : son image cède (0 → 1).
 * Le focus parti pendant la vidéo, l'image revient d'un coup, à l'image même
 * où la scène se coupe (tv-core `previewZoneWatchingMs`, `previewStageCut`) :
 * `stage` est l'opacité de la vidéo elle-même, à multiplier.
 */
export function useSceneWatch(): { watch: SharedValue<number>; stage: SharedValue<number> } {
  const reduced = useReducedMotion();
  const surface = useStageSurface(HERO_STAGE_KEY);
  const watch = useSharedValue(0);
  useEffect(() => {
    const watched = surface === "watching";
    watch.value = motionTo(watched ? 1 : 0, previewZoneWatchingMs(watched, surface !== "away"), reduced);
  }, [surface, watch, reduced]);
  const stage = useStageShown(1);
  return { watch, stage };
}
