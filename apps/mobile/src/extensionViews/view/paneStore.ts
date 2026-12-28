/**
 * Ce qui change VITE dans une vue, hors de React : les gestes en vol, l'état voulu avant la réponse, ce qu'on a déplié, la
 * sélection. Un magasin par vue ouverte : un bouton qui travaille ne redessine que lui, jamais la page.
 */
import { useSyncExternalStore } from "react";
import type { ViewGridItem, ViewListItem, ViewMore, ViewState } from "../types";

/** Les pages suivantes déjà lues d'une collection. */
export interface MorePages {
  items: (ViewListItem | ViewGridItem)[];
  /** `undefined` : aucune page lue encore, c'est le `more` de la vue qui vaut. */
  next: ViewMore | null | undefined;
  loading: boolean;
}

export interface Pane {
  /** `<portée>/<geste>` des gestes en vol. */
  running: ReadonlySet<string>;
  /** Les clés qu'un changement en attente a touchées, et leur valeur voulue. */
  wanted: ViewState | null;
  /** Ce qu'on a déplié ou replié, par la place du nœud. */
  open: Readonly<Record<string, boolean>>;
  /** La liste où l'on choisit, et ce qui l'est. */
  picking: { list: string; ids: ReadonlySet<string> } | null;
  more: Readonly<Record<string, MorePages>>;
  /** Ce qui est montré vient de l'extension, à l'instant. Faux : c'est ce qu'on en savait, sa réponse est en route. */
  fresh: boolean;
  /** Monte à chaque état voisin lu d'avance. */
  warmed: number;
}

const FIRST: Pane = { running: new Set(), wanted: null, open: {}, picking: null, more: {}, fresh: false, warmed: 0 };

export interface PaneStore {
  get: () => Pane;
  set: (change: Partial<Pane>) => void;
  subscribe: (tell: () => void) => () => void;
}

export function createPane(): PaneStore {
  let now = FIRST;
  const watchers = new Set<() => void>();
  return {
    get: () => now,
    set: (change) => {
      now = { ...now, ...change };
      watchers.forEach((tell) => tell());
    },
    subscribe: (tell) => {
      watchers.add(tell);
      return () => { watchers.delete(tell); };
    },
  };
}

/** Attend la réponse de l'extension, si elle est en route ; au plus `patience`. Faux : elle n'est pas venue. */
export function whenFresh(pane: PaneStore, patience: number): Promise<boolean> {
  if (pane.get().fresh) return Promise.resolve(true);
  return new Promise((resolve) => {
    const settle = (came: boolean) => { off(); clearTimeout(timer); resolve(came); };
    const off = pane.subscribe(() => { if (pane.get().fresh) settle(true); });
    const timer = setTimeout(() => settle(false), patience);
  });
}

/** Un morceau du magasin : le composant ne se redessine que si ce morceau change. */
export function usePane<T>(pane: PaneStore, read: (now: Pane) => T): T {
  return useSyncExternalStore(pane.subscribe, () => read(pane.get()), () => read(pane.get()));
}
