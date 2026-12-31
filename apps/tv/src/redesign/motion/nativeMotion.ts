import { useReducedMotion } from "react-native-reanimated";
import { BRIEF_MAX_MS } from "@tentacle-tv/tv-core";
import { RENDER } from "../render/renderProfile";
import { MOTION_ENABLED } from "./motion";

/**
 * La durée d'un mouvement que joue une VUE NATIVE (la piste d'une rangée, le
 * cadre d'une image) : la même règle que `motionTo` — nulle sans mouvement ou
 * « Réduire les animations » demandé, bornée par le mouvement bref du profil
 * Lite.
 */
export function useMotionMs(ms: number): number {
  const reduced = useReducedMotion();
  if (reduced || !MOTION_ENABLED) return 0;
  return RENDER.motionStyle === "brief" ? Math.min(ms, BRIEF_MAX_MS) : ms;
}
