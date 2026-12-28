/** Les règles des lignes qu'on glisse et qu'on range, sans React : `swipe()` et `sort()` de la maquette. */
import { clamp } from "./springConfig";

/** Au-delà, lâcher la ligne vaut le geste. */
export const ROW_COMMIT = 110;
/** L'élan compte pour ce temps de course de plus, en secondes. */
export const ROW_REACH = 0.12;

export type RowOutcome = "left" | "right" | "rightFar" | "stay";

/** Un SECOND geste du même côté, plus loin : à mi-ligne, jamais collé au premier, jamais au bout du bras sur une tablette. */
export function rowFar(width: number): number {
  "worklet";
  return clamp(width * 0.5, ROW_COMMIT + 72, 260);
}

/**
 * `right` : glissée vers la droite. Un côté sans geste ne se déclenche jamais. `far` : là où commence le second geste ; il ne vaut
 * que ce que l'œil a vu — la ligne y est —, un élan seul ne va pas plus loin que le premier.
 */
export function rowOutcome(x: number, velocity: number, left: boolean, right: boolean, far = Infinity): RowOutcome {
  "worklet";
  if (x >= far && right) return "rightFar";
  const landing = x + velocity * ROW_REACH;
  if (landing > ROW_COMMIT && right) return "right";
  if (landing < -ROW_COMMIT && left) return "left";
  return "stay";
}

/** La ligne suit le doigt ; du côté où il n'y a rien à faire, elle résiste. */
export function rowOffset(dx: number, left: boolean, right: boolean): number {
  "worklet";
  if ((dx > 0 && right) || (dx < 0 && left)) return dx;
  return Math.sign(dx) * Math.min(24, Math.abs(dx) * 0.16);
}

/** La place visée par une ligne tenue. */
export function orderTarget(from: number, dy: number, rowHeight: number, count: number): number {
  "worklet";
  return clamp(from + Math.round(dy / rowHeight), 0, count - 1);
}

/** De combien une autre ligne s'écarte pour laisser la place. */
export function orderShift(index: number, from: number, to: number, rowHeight: number): number {
  "worklet";
  if (index === from) return 0;
  if (from < index && index <= to) return -rowHeight;
  if (to <= index && index < from) return rowHeight;
  return 0;
}
