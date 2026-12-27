/**
 * La file à venir, à plat pour la liste qu'on range : le titre de chaque part, puis ses entrées, toutes de la même hauteur (la
 * liste ne monte que ce qui se voit). Une entrée ne se glisse que DANS sa part.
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
  /** Les entrées d'une part, par leur clé. */
  uids: (part: QueuePart) => string[];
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
    uids: (part) => (rows?.[part] ?? []).map((entry) => entry.uid),
  };
}

/**
 * Un lâcher, dit au moteur : l'entrée, et sa place dans SA part. Il se lit sur la file que le doigt tenait, et se range dans
 * celle d'aujourd'hui, qui a pu avancer d'un titre : l'entrée et ses voisines s'y retrouvent par leur clé, jamais par leur
 * rang. `null` : hors de sa part, ou l'entrée joue déjà.
 */
export function dropOf(held: QueueLines, now: QueueLines, from: number, to: number): { uid: string; toIndex: number } | null {
  const line = held.lines[from];
  if (line?.kind !== "entry") return null;
  const { min, max } = held.bounds(from);
  if (to < min || to > max) return null;
  const { uid } = line.entry;
  const today = now.uids(line.part);
  if (!today.includes(uid)) return null;
  const others = today.filter((other) => other !== uid);
  const around = held.uids(line.part).filter((other) => other !== uid);
  const after = around.slice(to - min).find((other) => others.includes(other));
  if (after !== undefined) return { uid, toIndex: others.indexOf(after) };
  const before = around.slice(0, to - min).reverse().find((other) => others.includes(other));
  return { uid, toIndex: before === undefined ? 0 : others.indexOf(before) + 1 };
}
