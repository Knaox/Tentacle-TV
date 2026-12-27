import { useSyncExternalStore } from "react";
import { AppState } from "react-native";

const subscribe = (listener: () => void) => {
  const sub = AppState.addEventListener("change", listener);
  return () => sub.remove();
};
/** La même chose, lue au passage, hors de React. */
export const isAppInFront = (): boolean => AppState.currentState !== "background";

/** L'app est-elle devant ? Le centre de contrôle ou un appel (`inactive`) ne l'en écartent pas : on revient dans la seconde. */
export function useAppInFront(): boolean {
  return useSyncExternalStore(subscribe, isAppInFront, isAppInFront);
}
