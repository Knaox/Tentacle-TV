import { indexOfSlot } from "./rowSlots";

/**
 * Les PLACES d'une page dont les RANGÉES se recyclent (Android TV) : une
 * bibliothèque de vingt genres, une liste triée par lettres. Toutes ses rangées
 * se ressemblent ; un pas de BAS ne monte donc pas la suivante, il redonne à la
 * plus lointaine, au-dessus, le contenu de celle qui va paraître.
 *
 * Mesuré avant (banc du 31/12) : quatre-vingt-dix composants et vingt-neuf vues
 * natives créés à CHAQUE pas vers le bas, et autant de défaits.
 *
 * - `behind` : les rangées gardées au-dessus du focus. HAUT, même tenu, doit les
 *   trouver prêtes ;
 * - `ahead` : celles d'en dessous, chargées avant de paraître ;
 * - `first` : ce que la page monte à son arrivée, avant tout focus.
 *
 * La page grandit d'une rangée par pas jusqu'à sa taille, puis glisse sans plus
 * jamais en changer : deux rangées montées ensemble n'ont pas la même place.
 *
 * Module pur. Les rangs partent de 0 ; `end` n'est pas compris.
 */
export const PAGE_SLOTS = { behind: 3, ahead: 3, first: 3 } as const;
/** Combien de rangées une page monte au plus. */
export const PAGE_SLOT_COUNT = PAGE_SLOTS.behind + 1 + PAGE_SLOTS.ahead;

export interface PageSlots {
  readonly start: number;
  readonly end: number;
}

/** Les rangées montées, le focus sur la rangée `rank` (-1 : au-dessus d'elles) ; le MÊME objet si rien ne change. */
export function pageSlotsAt(previous: PageSlots | null, rank: number, total: number): PageSlots {
  const start = Math.max(0, Math.min(rank - PAGE_SLOTS.behind, total - PAGE_SLOT_COUNT));
  const wanted = Math.max(PAGE_SLOTS.first, rank + 1 + PAGE_SLOTS.ahead - start, previous ? previous.end - previous.start : 0);
  const end = Math.min(total, start + Math.min(PAGE_SLOT_COUNT, wanted));
  return previous && previous.start === start && previous.end === end ? previous : { start, end };
}

/** La place d'une rangée : la même toutes les `PAGE_SLOT_COUNT` rangées. */
export function pageSlotOf(rank: number): number {
  return rank % PAGE_SLOT_COUNT;
}

/** Le rang que porte une place, la fenêtre commençant à `start` ; au-delà de sa fin, la place est vide. */
export function rankOfSlot(slot: number, start: number): number {
  return indexOfSlot(slot, start, PAGE_SLOT_COUNT);
}
