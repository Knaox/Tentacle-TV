/** Les deux feuilles de la soirée qui s'ouvrent de partout (une fiche, l'accueil, le lecteur, la salle) : une à la fois. */
import { useSyncExternalStore } from "react";

export type RoomSheet = "invite" | "inbox";

let current: RoomSheet | null = null;
const listeners = new Set<() => void>();

export function setRoomSheet(next: RoomSheet | null): void {
  if (next === current) return;
  current = next;
  listeners.forEach((tell) => tell());
}

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
};
const read = () => current;

export const useRoomSheet = (): RoomSheet | null => useSyncExternalStore(subscribe, read, read);
