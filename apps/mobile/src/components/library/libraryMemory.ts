/**
 * OÙ L'ON EN ÉTAIT dans chaque bibliothèque, le temps d'un lancement : laquelle, son tri et ses filtres, sa place. Revenir
 * à une bibliothèque la rouvre telle qu'on l'a laissée. Un autre compte repart de rien.
 */
import type { Browse } from "@/components/filters/useBrowse";

export interface Place {
  browse?: Pick<Browse, "state" | "sorts" | "posed">;
  /** Le défilement, en points. */
  y: number;
  /** Les titres qu'il y avait : un mur plus court ne se rouvre pas au milieu de rien. */
  titles: number;
}

let owner: string | null = null;
let last: string | null = null;
const places = new Map<string, Place>();

/** À qui sont ces places. */
export function rememberFor(user: string | null): void {
  if (owner === user) return;
  owner = user;
  last = null;
  places.clear();
}

export const lastLibrary = (): string | null => last;
export function setLastLibrary(id: string): void { last = id; }

export const placeOf = (id: string): Place => places.get(id) ?? { y: 0, titles: 0 };
export function keepPlace(id: string, change: Partial<Place>): void {
  places.set(id, { ...placeOf(id), ...change });
}
