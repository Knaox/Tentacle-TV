/** Ce que la page de l'onglet dit à l'en-tête posé au-dessus d'elle : ses rubriques, sa recherche. Rien : l'en-tête d'ordinaire. */
import { useSyncExternalStore } from "react";
import type { ViewTab } from "../types";
import type { SearchFieldOf } from "../nodes/plan";

export interface PageHead {
  /** La page qui parle. */
  owner: string;
  title: string;
  tabs: readonly ViewTab[];
  value: string;
  choose: (value: string) => void;
  search: { field: SearchFieldOf; change: (text: string) => void } | null;
}

let head: PageHead | null = null;
const watchers = new Set<() => void>();
const same = (a: PageHead | null, b: PageHead | null) => a === b || (!!a && !!b && a.owner === b.owner && a.tabs === b.tabs && a.value === b.value && a.search?.field === b.search?.field && a.title === b.title);

export function setHead(next: PageHead | null): void {
  if (same(head, next)) return;
  head = next;
  watchers.forEach((tell) => tell());
}
/** La page s'en va, ou n'a plus de rubriques : seulement si c'est encore elle qui parle. */
export const clearHead = (owner: string): void => { if (head?.owner === owner) setHead(null); };
const watch = (tell: () => void) => { watchers.add(tell); return () => { watchers.delete(tell); }; };
export const usePageHead = (): PageHead | null => useSyncExternalStore(watch, () => head, () => head);
export const useHasHead = (): boolean => useSyncExternalStore(watch, () => head !== null, () => head !== null);
