/**
 * Octave (mobile) — les RANGÉES de la file du lecteur, à plat pour la liste de tri : le titre de chaque file
 * (règle partagée `queueSections`, les suggestions de la lecture continue à part), puis ses entrées ; toutes de la même hauteur (la liste se virtualise sans
 * mesurer). Une entrée ne se glisse que DANS sa file (`bounds`), et un lâcher devient la place dans SA file
 * (`queueActions.move`). Pur : `queueRows.test.ts`.
 */

import { queueSections, splitContextSuggestions, type QueueItem, type QueueState } from "@tentacle-tv/shared/octave";

/**
 * `suggestions` : les titres de la lecture continue, à part sous « Suggestions pour la suite » (S1205) — ils restent
 * au bout de la suite du contexte (la règle partagée), on ne les mêle jamais aux titres de la playlist.
 */
export type QueueSection = "user" | "context" | "suggestions";

export type QueueRow =
  | { kind: "header"; key: string; section: QueueSection; clearable: boolean }
  | { kind: "item"; key: string; item: QueueItem; section: QueueSection };

export interface QueueRows {
  rows: QueueRow[];
  /** Les places permises à la rangée `index` (entre la première et la dernière entrée de sa file). */
  bounds: (index: number) => { min: number; max: number };
  /** Un lâcher `from → to` (rangs des rangées) : l'entrée et sa place dans SA file ; `null` hors d'une file. */
  moveOf: (from: number, to: number) => { uid: string; toIndex: number } | null;
}

export function queueRows(queue: QueueState): QueueRows {
  const { userQueue, contextQueue } = queueSections(queue);
  const { context, suggestions } = splitContextSuggestions(contextQueue);
  const rows: QueueRow[] = [];
  const empty = { start: 0, end: -1 };
  const spans: Record<QueueSection, { start: number; end: number }> = { user: empty, context: empty, suggestions: empty };
  const push = (section: QueueSection, items: readonly QueueItem[]) => {
    if (items.length === 0) return;
    rows.push({ kind: "header", key: `h:${section}`, section, clearable: section === "user" });
    spans[section] = { start: rows.length, end: rows.length + items.length - 1 };
    for (const item of items) rows.push({ kind: "item", key: item.uid, item, section });
  };
  push("user", userQueue);
  push("context", context);
  push("suggestions", suggestions);
  // Une suggestion se glisse parmi les suggestions : sa place dans la suite du contexte vient après ses titres.
  const offset: Record<QueueSection, number> = { user: 0, context: 0, suggestions: context.length };
  const bounds = (index: number) => {
    const row = rows[index];
    if (!row || row.kind === "header") return { min: index, max: index };
    const span = spans[row.section];
    return { min: span.start, max: span.end };
  };
  const moveOf = (from: number, to: number) => {
    const row = rows[from];
    if (!row || row.kind !== "item") return null;
    const span = spans[row.section];
    if (to < span.start || to > span.end) return null;
    return { uid: row.item.uid, toIndex: to - span.start + offset[row.section] };
  };
  return { rows, bounds, moveOf };
}
