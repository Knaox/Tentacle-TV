/**
 * Octave mobile — « déjà dans la playlist » : la question d'un ajout, pour un titre ou pour un lot (le moteur compte les
 * doublons). Une à la fois ; une nouvelle remplace l'ancienne, qui se résout en « rien ».
 */
import { useSyncExternalStore } from "react";

export type DuplicateChoice = "all" | "skip" | "cancel";

export interface DuplicateAsk {
  /** Le titre, quand il est seul. */
  title: string | null;
  duplicates: number;
  total: number;
  playlist: string;
}

let current: (DuplicateAsk & { resolve: (choice: DuplicateChoice) => void }) | null = null;
const listeners = new Set<() => void>();
const emit = () => listeners.forEach((listener) => listener());
const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
};
const read = (): DuplicateAsk | null => current;

export function askDuplicates(ask: DuplicateAsk): Promise<DuplicateChoice> {
  current?.resolve("cancel");
  return new Promise((resolve) => {
    current = { ...ask, resolve };
    emit();
  });
}

export function answerDuplicates(choice: DuplicateChoice): void {
  const asked = current;
  current = null;
  emit();
  asked?.resolve(choice);
}

export const useDuplicateAsk = (): DuplicateAsk | null => useSyncExternalStore(subscribe, read, read);
