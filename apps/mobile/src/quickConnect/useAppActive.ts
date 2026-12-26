import { useSyncExternalStore } from "react";
import { AppState } from "react-native";

const subscribe = (listener: () => void) => {
  const sub = AppState.addEventListener("change", listener);
  return () => sub.remove();
};
const read = () => AppState.currentState !== "background";

/** L'app est-elle devant ? Le centre de contrôle ou un appel (`inactive`) ne l'en écartent pas. */
export function useAppActive(): boolean {
  return useSyncExternalStore(subscribe, read, read);
}
