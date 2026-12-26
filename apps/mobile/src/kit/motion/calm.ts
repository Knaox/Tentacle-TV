/**
 * Le mouvement réduit d'iOS et d'Android, lisible des deux fils : `isCalm()` en JavaScript,
 * `calmValue.value` dans un worklet. Suivi en direct : le réglage du système s'applique sans relancer
 * l'app (`useReducedMotion` de Reanimated n'est lu qu'au démarrage).
 */
import { useSyncExternalStore } from "react";
import { AccessibilityInfo } from "react-native";
import { makeMutable } from "react-native-reanimated";

export const calmValue = makeMutable(false);

let calm = false;
const listeners = new Set<() => void>();

function setCalm(next: boolean): void {
  if (calm === next) return;
  calm = next;
  calmValue.value = next;
  listeners.forEach((notify) => notify());
}

AccessibilityInfo.isReduceMotionEnabled?.().then(setCalm).catch(() => {});
AccessibilityInfo.addEventListener?.("reduceMotionChanged", setCalm);

/** Le système demande-t-il moins de mouvement ? (fil JavaScript) */
export function isCalm(): boolean {
  return calm;
}

export function useCalm(): boolean {
  return useSyncExternalStore((notify) => {
    listeners.add(notify);
    return () => { listeners.delete(notify); };
  }, isCalm);
}
