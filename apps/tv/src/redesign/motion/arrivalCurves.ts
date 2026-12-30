import { Easing, withTiming } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import type { SceneDrift } from "../hero/sceneLayout";
import { springMs } from "./spring";

/** Les courbes d'une page qui arrive, partagées par la page (`ArrivalPage`) et par l'image en vol (`FlyingArt`). */

export const FLY = TV_MOTION.spring.fly;
export const FLY_MS = springMs(FLY);

/** Où la dérive en est, pour une image de cette largeur. */
export function driftAt(away: number, drift: SceneDrift, width: number) {
  "worklet";
  return [{ translateX: away * width * drift.shift }, { scale: 1 + away * (drift.scale - 1) }];
}

/** Le voile s'épaissit pendant le vol. */
export const thicken = () => withTiming(1, { duration: 520, easing: Easing.bezier(0, 0, 0.58, 1) });
