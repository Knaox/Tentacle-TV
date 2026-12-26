/**
 * Mettre une valeur en mouvement, depuis JavaScript ou un worklet :
 *
 *   x.value = springTo(0, "settle", { velocity });
 *
 * Une valeur déjà en mouvement repart d'où elle est, avec sa vitesse (Reanimated l'ajoute à celle qu'on
 * donne : après un geste, la valeur est immobile et la vitesse est celle du doigt). En mouvement réduit,
 * la valeur va droit à sa place : c'est à la surface de fondre (`useCalm`, `fadeTo`).
 */
import { Easing, ReduceMotion, withSpring, withTiming } from "react-native-reanimated";
import { calmValue, isCalm } from "./calm";
import { SPRINGS, springPhysics, type SpringName } from "./springConfig";

export * from "./springConfig";

/** La courbe de ce que le doigt ne touche pas : vive au départ, posée à l'arrivée. */
export const EASE = Easing.bezier(0.23, 1, 0.32, 1);

/** Durées, en millisecondes. Rien de plus long pour un geste de tous les jours. */
export const TIME = { press: 160, fade: 180, tab: 210, exit: 220, fold: 420 } as const;

/** Lisible des deux fils : lire une valeur partagée depuis JavaScript arrêterait le fil d'interface. */
function still(): boolean {
  "worklet";
  return (globalThis as { _WORKLET?: boolean })._WORKLET ? calmValue.value : isCalm();
}

/** Le mouvement réduit se décide ici : laissé à Reanimated, il couperait aussi les fondus, qui doivent rester. */
const OURS = ReduceMotion.Never;

interface SpringOptions {
  /** Unités par seconde, dans le sens de la valeur. */
  velocity?: number;
  /** En deçà, la valeur est arrivée. 0,001 pour une avancée de 0 à 1 ; 0,3 pour des points. */
  precision?: number;
  onDone?: (finished?: boolean) => void;
}

export function springTo(to: number, name: SpringName, { velocity = 0, precision = 0.001, onDone }: SpringOptions = {}): number {
  "worklet";
  if (still()) return withTiming(to, { duration: 0, reduceMotion: OURS }, onDone);
  return withSpring(
    to,
    { ...springPhysics(SPRINGS[name]), velocity, restDisplacementThreshold: precision, restSpeedThreshold: precision * 12, reduceMotion: OURS },
    onDone,
  );
}

/** Une avancée sur la courbe de l'app ; immédiate en mouvement réduit. */
export function timeTo(to: number, duration: number, onDone?: (finished?: boolean) => void): number {
  "worklet";
  return withTiming(to, { duration: still() ? 0 : duration, easing: EASE, reduceMotion: OURS }, onDone);
}

/** Un fondu : il reste, même en mouvement réduit. */
export function fadeTo(to: number, duration: number = TIME.fade, onDone?: (finished?: boolean) => void): number {
  "worklet";
  return withTiming(to, { duration, easing: EASE, reduceMotion: OURS }, onDone);
}
