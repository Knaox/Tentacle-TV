import { useSyncExternalStore } from "react";
import type { MetaItem } from "../../hero/MetaLine";

/** Ce que la tête d'un mur dit de l'affiche visée. */
export interface WallTold {
  id: string;
  title: string;
  /** « 1958   2 h 08   Thriller, Romance   4K   VF · VOSTFR   ★ 8,2 ». */
  meta: MetaItem[];
  overview?: string;
}

/**
 * Ce que l'on vise, tenu HORS du rendu de la page : un pas du focus ne redessine
 * que la tête du mur et une barre du spectre. L'intégration écrit, la tête
 * s'abonne. `index` : le rang de l'affiche visée (la barre du spectre).
 */
export interface WallToldSource {
  get: () => { told: WallTold | null; index: number };
  subscribe: (listener: () => void) => () => void;
}

export interface WallToldStore extends WallToldSource {
  set: (told: WallTold | null, index: number) => void;
}

export function createWallTold(): WallToldStore {
  let value: { told: WallTold | null; index: number } = { told: null, index: 0 };
  const listeners = new Set<() => void>();
  return {
    get: () => value,
    set(told, index) {
      if (told === value.told && index === value.index) return;
      value = { told, index };
      listeners.forEach((listener) => listener());
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

export const useWallTold = (source: WallToldSource): WallTold | null => useSyncExternalStore(source.subscribe, () => source.get().told);
export const useWallIndex = (source: WallToldSource): number => useSyncExternalStore(source.subscribe, () => source.get().index);
