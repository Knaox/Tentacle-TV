/**
 * La file à venir, à plat pour la liste qu'on range : le titre de chaque part, puis ses entrées, toutes de la même hauteur (la
 * liste ne monte que ce qui se voit). Une entrée ne se glisse que DANS sa part, et un lâcher devient sa place pour le moteur.
 * Pur : `queueRows.test.ts`.
 */
import type { OctaveQueueRow } from "@tentacle-tv/core/generated/octave/OctaveQueueRow";
import type { OctaveQueueRows } from "@tentacle-tv/core/generated/octave/OctaveQueueRows";

/** Ce qu'on a ajouté soi-même ; la suite de ce qui joue ; les titres de la lecture continue, au bout. */
export type QueuePart = "user" | "context" | "suggested";

export type QueueLine =
  | { kind: "head"; key: string; part: QueuePart }
  | { kind: "entry"; key: string; part: QueuePart; entry: OctaveQueueRow };

export interface QueueLines {
  lines: QueueLine[];
  /** Les places permises à la ligne `index` : celles de sa part. */
  bounds: (index: number) => { min: number; max: number };
  /** Un lâcher, dit au moteur : l'entrée et sa place dans sa file ; `null` hors de sa part. */
  moveOf: (from: number, to: number) => { uid: string; toIndex: number } | null;
}

const PARTS: readonly QueuePart[] = ["user", "context", "suggested"];

export function queueLines(rows: Pick<OctaveQueueRows, QueuePart> | null): QueueLines {
  const lines: QueueLine[] = [];
  const spans = new Map<QueuePart, { min: number; max: number }>();
  for (const part of PARTS) {
    const entries = rows?.[part] ?? [];
    if (entries.length === 0) continue;
    lines.push({ kind: "head", key: `head:${part}`, part });
    spans.set(part, { min: lines.length, max: lines.length + entries.length - 1 });
    for (const entry of entries) lines.push({ kind: "entry", key: entry.uid, part, entry });
  }
  const spanOf = (index: number) => {
    const line = lines[index];
    return line?.kind === "entry" ? spans.get(line.part) : undefined;
  };
  return {
    lines,
    bounds: (index) => spanOf(index) ?? { min: index, max: index },
    moveOf: (from, to) => {
      const line = lines[from];
      const span = spanOf(from);
      if (line?.kind !== "entry" || !span || to < span.min || to > span.max) return null;
      // Pour le moteur, les suggestions sont au bout de la suite : leurs places viennent après celles de ses titres.
      const before = line.part === "suggested" ? rows?.context.length ?? 0 : 0;
      return { uid: line.entry.uid, toIndex: to - span.min + before };
    },
  };
}
