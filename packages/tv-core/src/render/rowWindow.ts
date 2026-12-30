/**
 * Ce qu'une page en rangées MONTE de ses rangées (« Mue TV », 30/12) : celles
 * qui sont à l'écran ou près d'y être, jamais les vingt. Une rangée hors de la
 * fenêtre garde sa place, vide, à sa hauteur : rien ne saute.
 *
 * Mesuré ou compté avant : vingt rangées pleines, 140 affiches montées, 150 Mo
 * d'images décodées pour deux rangées visibles.
 *
 * - `ahead` : montées d'avance sous le focus — une flèche tenue descend moins
 *   vite que les rangées ne se montent ;
 * - `behind` : gardées au-dessus ;
 * - `keep` : au-delà, une rangée se démonte. L'écart entre `ahead` et `keep`
 *   évite de monter et démonter à chaque aller-retour.
 *
 * Module pur. Les rangs partent de 0, `total` rangées.
 */
export const ROW_WINDOW = { ahead: 3, behind: 2, keep: 5 } as const;

export interface RowWindow {
  /** Première et dernière rangées montées, comprises ; `end` < `start` : aucune. */
  readonly start: number;
  readonly end: number;
}

/** La fenêtre une fois le focus à `rank` (-1 : au-dessus des rangées) ; le MÊME objet si rien ne change. */
export function rowWindowAt(previous: RowWindow | null, rank: number, total: number): RowWindow {
  const start = Math.max(0, rank - ROW_WINDOW.behind);
  const end = Math.min(total - 1, rank + ROW_WINDOW.ahead);
  if (!previous) return { start, end };
  const next = {
    start: Math.min(start, Math.max(previous.start, rank - ROW_WINDOW.keep)),
    end: Math.max(end, Math.min(previous.end, rank + ROW_WINDOW.keep, total - 1)),
  };
  return next.start === previous.start && next.end === previous.end ? previous : next;
}

export function inRowWindow(window: RowWindow, rank: number): boolean {
  return rank >= window.start && rank <= window.end;
}
