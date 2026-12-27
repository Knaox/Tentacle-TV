/** L'élément dont on tient la feuille des gestes : un magasin, pour qu'une carte l'ouvre sans crochet ni rendu. */
import { useSyncExternalStore } from "react";
import type { ActOptions } from "../act/ViewScope";
import type { ViewAction, ViewBadge } from "../types";
import type { PaneStore } from "../view/paneStore";

export interface HeldItem {
  /** La vue d'où il vient : elle seule montre sa feuille. */
  pane: PaneStore;
  title: string;
  note: string | null;
  image?: string | null;
  badges: readonly ViewBadge[];
  open: ViewAction | null;
  primary: ViewAction | null;
  actions: readonly ViewAction[];
  at: string;
  from: ActOptions["from"];
}

let held: HeldItem | null = null;
const watchers = new Set<() => void>();
const put = (next: HeldItem | null) => { held = next; watchers.forEach((tell) => tell()); };

export const holdItem = (item: HeldItem): void => put(item);
export const releaseItem = (): void => { if (held) put(null); };
const watch = (tell: () => void) => { watchers.add(tell); return () => { watchers.delete(tell); }; };
export function useHeldItem(pane: PaneStore): HeldItem | null {
  const read = () => (held?.pane === pane ? held : null);
  return useSyncExternalStore(watch, read, read);
}
