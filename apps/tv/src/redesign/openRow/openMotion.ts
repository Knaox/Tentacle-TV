import { withDelay, withSpring, withTiming } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { OPEN_CARD_LIFT, OPEN_CARD_MOTION } from "@tentacle-tv/tv-core";
import { EASE, MOTION_ENABLED, motionTo, springOf } from "../motion/motion";
import { focusScale } from "../render/focusScale";
import { RENDER } from "../render/renderProfile";

/**
 * L'ouverture d'une carte (artefact « Mue TV ») : sur Apple TV, le ressort d'un
 * panneau (`SP.panel`) dans les deux sens — elle, son cadre et les cartes qui la
 * suivent ensemble ; sur Android TV, un glissement de 280 ms.
 */
const PANEL = springOf(TV_MOTION.spring.panel);
const SPRINGS: boolean = RENDER.travel;

export function openTo(target: number, instant: boolean) {
  "worklet";
  if (instant || !MOTION_ENABLED) return target;
  return SPRINGS ? withSpring(target, PANEL) : motionTo(target, OPEN_CARD_MOTION.openMs);
}

/** Le rabat paraît juste après le début de l'ouverture, en un fondu bref. */
export function flapIn(instant: boolean) {
  "worklet";
  if (instant || !MOTION_ENABLED) return 1;
  return withDelay(OPEN_CARD_MOTION.flapDelayMs, withTiming(1, { duration: OPEN_CARD_MOTION.flapMs, easing: EASE.out }));
}

/** Ce que la carte focalisée grossit, depuis son centre ; 1 sur Android TV. */
export const LIFT: number = focusScale(OPEN_CARD_LIFT);

/**
 * L'agrandissement d'une carte dont la largeur change, depuis SON centre : posé
 * sur une vue ancrée à gauche (`transformOrigin: "0% 50%"`), l'affiche de la
 * cible et la carte ouverte le partagent sans se décaler l'une de l'autre.
 */
export function liftAt(lift: number, width: number) {
  "worklet";
  const scale = 1 + (LIFT - 1) * lift;
  return [{ translateX: (-width * (scale - 1)) / 2 }, { scale }];
}
