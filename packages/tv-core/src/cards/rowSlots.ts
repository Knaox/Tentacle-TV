/**
 * Les PLACES d'une rangée dont les vues se recyclent (Android TV) : une rangée
 * de quarante titres n'a jamais plus de vues que n'en demande l'écran, et un pas
 * du focus n'en crée aucune — la carte qui sort d'un bout redevient celle qui
 * entre par l'autre.
 *
 * Mesuré avant (banc du 31/12) : une rangée montait la suite par paquets de huit
 * cartes, soit cinquante vues natives d'un coup sous une flèche tenue, et les
 * gardait toutes.
 *
 * - `behind` : les cartes gardées à gauche du focus. Elles sont effacées, mais
 *   GAUCHE doit les trouver, image prête, même tenue ;
 * - `ahead` : au-delà de la dernière qui se voit, au moins. Le temps qu'une image arrive ;
 * - `batch` : la fenêtre avance de ce nombre de cartes à la fois. Reprendre une
 *   vue coûte un passage de React dans toute la page, quel que soit le nombre de
 *   vues reprises : trois ensemble tous les trois pas, au lieu d'une à chacun.
 *
 * La fenêtre a toujours la même taille tant que la rangée la remplit : deux
 * cartes montées ensemble n'ont donc jamais la même place (`slotOf`).
 *
 * Module pur. Les rangs partent de 0 ; `end` n'est pas compris.
 */
export const ROW_SLOTS = { behind: 4, ahead: 3, batch: 3 } as const;

export interface RowSlots {
  readonly start: number;
  readonly end: number;
}

/** Combien de cartes une rangée monte au plus, `head` étant ce que l'écran en montre depuis son retrait. */
export function rowSlotCount(head: number, total: number): number {
  return Math.max(0, Math.min(total, head + ROW_SLOTS.behind + ROW_SLOTS.ahead + ROW_SLOTS.batch - 1));
}

/** Les cartes montées, la carte `at` posée au retrait (0 : la rangée est au début) ; le MÊME objet si rien ne change. */
export function rowSlotsAt(previous: RowSlots | null, at: number, head: number, total: number): RowSlots {
  const count = rowSlotCount(head, total);
  const first = Math.max(0, at - ROW_SLOTS.behind);
  const start = Math.max(0, Math.min(first - (first % ROW_SLOTS.batch), total - count));
  const end = start + count;
  return previous && previous.start === start && previous.end === end ? previous : { start, end };
}

/** La place (la vue) d'une carte : la même tous les `count` rangs. */
export function slotOf(index: number, count: number): number {
  return count > 0 ? index % count : 0;
}

/** Le rang que porte une place, la fenêtre commençant à `start` : l'inverse de `slotOf`. */
export function indexOfSlot(slot: number, start: number, count: number): number {
  return count > 0 ? start + ((slot - slotOf(start, count) + count) % count) : start;
}

/**
 * Les rangs montés, `limit` au plus, dans l'ordre des PLACES — jamais dans celui des
 * rangs : revenir en arrière met la carte qui entre devant toutes les autres, et React
 * déplaçait alors chaque vue de la rangée, la focalisée comprise, retirée puis remise.
 */
export function slotIndexes({ start, end }: RowSlots, count: number, limit: number): number[] {
  const shown = Math.min(end, start + limit);
  return Array.from({ length: count }, (_, slot) => indexOfSlot(slot, start, count)).filter((index) => index < shown);
}

/** Une liste neuve : la fenêtre suit le TITRE qu'elle montrait au retrait, s'il y est encore. */
export function rowSlotsAnchor(at: number, heldId: string | null, cards: readonly { id: string }[]): number {
  const last = Math.max(0, cards.length - 1);
  if (heldId === null || cards[at]?.id === heldId) return Math.min(at, last);
  const moved = cards.findIndex((card) => card.id === heldId);
  return moved >= 0 ? moved : Math.min(at, last);
}
