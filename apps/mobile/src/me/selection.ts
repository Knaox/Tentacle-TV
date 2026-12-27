/** Sur une tablette, la page de réglages montrée à droite de la liste : gardée quand on ouvre un écran et qu'on en revient. */
import { useSyncExternalStore } from "react";
import type { MeSectionId } from "./plan";

let chosen: MeSectionId | null = null;
const watchers = new Set<() => void>();

/** `null` : « Moi » lui-même. */
export function chooseSection(id: MeSectionId | null): void {
  if (chosen === id) return;
  chosen = id;
  watchers.forEach((tell) => tell());
}

const watch = (tell: () => void) => { watchers.add(tell); return () => { watchers.delete(tell); }; };
export const useChosenSection = (): MeSectionId | null => useSyncExternalStore(watch, () => chosen, () => chosen);
