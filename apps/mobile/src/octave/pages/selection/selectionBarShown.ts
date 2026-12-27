/** Octave mobile — la barre de sélection est à l'écran : ce qui flotte au même endroit (la pastille « Hors ligne ») lui laisse la place. */
import { useEffect, useSyncExternalStore } from "react";

let shown = 0;
const readers = new Set<() => void>();
const change = (by: number) => { shown += by; readers.forEach((tell) => tell()); };
const subscribe = (tell: () => void) => {
  readers.add(tell);
  return () => { readers.delete(tell); };
};
const read = () => shown > 0;

/** À la barre elle-même. */
export function useSaySelectionBar(): void {
  useEffect(() => { change(1); return () => change(-1); }, []);
}

export const useSelectionBarShown = (): boolean => useSyncExternalStore(subscribe, read, read);
