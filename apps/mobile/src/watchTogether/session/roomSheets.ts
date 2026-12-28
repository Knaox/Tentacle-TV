/** Les feuilles de la soirée qui s'ouvrent de partout (une fiche, l'accueil, le lecteur, la salle) : une à la fois. `chat` : la
 *  conversation, hors du film et de la salle (`away/`). */
import { useSyncExternalStore } from "react";

export type RoomSheet = "invite" | "inbox" | "chat";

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
