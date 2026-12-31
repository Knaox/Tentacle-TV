/**
 * Octave mobile — la sélection d'UNE liste de titres : un seul magasin pour toute l'app, une liste à la fois. « Sélectionner » (ou
 * « Modifier ») l'ouvre vide ; un toucher coche ou décoche, tout de suite et ici ; « Terminé » la ferme. La liste qui se démonte
 * emporte sa sélection ; un titre qui la quitte quitte la sélection. Ce que la barre offre alors, le moteur le dit
 * (`MobileSelectionBar`).
 */

import { useCallback, useEffect, useId, useMemo, useRef, useSyncExternalStore } from "react";

interface SelectionState {
  /** La liste en sélection ; `null` : aucune. */
  owner: string | null;
  keys: ReadonlySet<string>;
}

const NONE: ReadonlySet<string> = new Set();
const CLOSED: SelectionState = { owner: null, keys: NONE };

let current: SelectionState = CLOSED;
const listeners = new Set<() => void>();
function set(next: SelectionState): void {
  if (next === current) return;
  current = next;
  listeners.forEach((l) => l());
}
const subscribe = (l: () => void) => {
  listeners.add(l);
  return () => listeners.delete(l);
};
const snapshot = () => current;

export interface TrackSelection {
  selecting: boolean;
  selected: ReadonlySet<string>;
  /** Les clés choisies, dans l'ordre de la liste. */
  chosen: string[];
  toggle: (key: string) => void;
  selectAll: () => void;
  start: () => void;
  clear: () => void;
}

export function useTrackSelection(order: readonly string[]): TrackSelection {
  const owner = useId();
  const state = useSyncExternalStore(subscribe, snapshot, snapshot);
  const orderRef = useRef(order);
  useEffect(() => {
    orderRef.current = order;
    if (current.owner !== owner || current.keys.size === 0) return;
    const here = new Set(order);
    const left = [...current.keys].filter((key) => here.has(key));
    if (left.length < current.keys.size) set({ owner, keys: new Set(left) });
  }, [order, owner]);
  useEffect(
    () => () => {
      if (current.owner === owner) set(CLOSED);
    },
    [owner],
  );
  const selecting = state.owner === owner;
  const selected = selecting ? state.keys : NONE;
  const toggle = useCallback((key: string) => {
    const keys = new Set(current.owner === owner ? current.keys : NONE);
    if (!keys.delete(key)) keys.add(key);
    set({ owner, keys });
  }, [owner]);
  const selectAll = useCallback(() => set({ owner, keys: new Set(orderRef.current) }), [owner]);
  const start = useCallback(() => set({ owner, keys: NONE }), [owner]);
  const clear = useCallback(() => {
    if (current.owner === owner) set(CLOSED);
  }, [owner]);
  const chosen = useMemo(() => order.filter((key) => selected.has(key)), [order, selected]);
  return { selecting, selected, chosen, toggle, selectAll, start, clear };
}

/** La place que prend la barre de sélection au bas d'une liste (la liste se rallonge d'autant : rien n'est caché). */
export const SELECTION_BAR_ROOM = 132;
