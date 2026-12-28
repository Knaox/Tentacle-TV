/**
 * La ligne « Votre groupe » de l'accueil porte elle-même le bouton du chat. Tant qu'elle est à sa place, en haut de la page, la
 * pastille flottante s'efface : elle tombait juste sur « Voir le groupe ».
 */
import { useSyncExternalStore } from "react";

let carried = false;
const listeners = new Set<() => void>();

export function setDoorCarried(next: boolean): void {
  if (next === carried) return;
  carried = next;
  listeners.forEach((tell) => tell());
}

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
};
const read = () => carried;

export const useDoorCarried = (): boolean => useSyncExternalStore(subscribe, read, read);
