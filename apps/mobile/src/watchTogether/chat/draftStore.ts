/** Le message en cours d'écriture, à part de l'écran : tourner le téléphone, fermer le chat ou changer de page ne l'efface pas. */
import { useSyncExternalStore } from "react";

let draft = "";
const listeners = new Set<() => void>();

export function writeDraft(text: string): void {
  if (text === draft) return;
  draft = text;
  listeners.forEach((tell) => tell());
}

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
};
export const readDraft = (): string => draft;

export const useDraft = (): string => useSyncExternalStore(subscribe, readDraft, readDraft);
