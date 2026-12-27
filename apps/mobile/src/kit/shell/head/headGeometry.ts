/** Le partage de l'en-tête d'une page : le retour, le titre, les gestes. Pur. */
import { HEADER } from "../headerSize";

/** Entre le titre et ce qui l'entoure. */
export const HEAD_GAP = 12;
/** Les gestes qu'on voit d'un coup, « ⋯ » compris. Au-delà, sur un téléphone, il ne reste rien au titre. */
export const HEAD_ACTIONS = { phone: 3, pad: 5 } as const;
/** Les bords d'une pilule de gestes. */
export const HEAD_PAD = 4;

export interface TitleBox { left: number; width: number }

/**
 * Où s'écrit le titre. Au milieu de l'ÉCRAN tant qu'il y tient entier ; sinon au plus près du milieu ; trop long, il prend toute
 * la place entre les deux côtés et se coupe. Jamais sous le retour, jamais sous un geste.
 */
export function titleBox(width: number, back: number, actions: number, natural: number): TitleBox {
  const from = back > 0 ? back + HEAD_GAP : 0;
  const to = width - (actions > 0 ? actions + HEAD_GAP : 0);
  const room = Math.max(0, to - from);
  const w = Math.min(natural, room);
  const middle = (width - w) / 2;
  return { left: Math.min(to - w, Math.max(from, middle)), width: w };
}

/** Ce que prend la pilule des gestes. */
export function actionsWidth(count: number): number {
  if (count <= 0) return 0;
  return count === 1 ? HEADER.height : count * HEADER.height + 2 * HEAD_PAD;
}

/**
 * Qui se montre, qui va dans « ⋯ ». Les premiers sont les plus utiles : ils restent. Un seul geste de trop en déplace deux : « ⋯ »
 * prend sa place parmi les autres.
 */
export function splitActions<T>(actions: readonly T[], more: number, limit: number): { shown: T[]; tucked: T[] } {
  if (actions.length + (more > 0 ? 1 : 0) <= limit) return { shown: [...actions], tucked: [] };
  return { shown: actions.slice(0, limit - 1), tucked: actions.slice(limit - 1) };
}
