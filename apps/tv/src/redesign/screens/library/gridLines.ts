import { useMemo, useRef } from "react";

export interface GridLineOf<C> {
  start: number;
  cards: C[];
}

/** Les cartes par lignes de `columns`. Une ligne inchangée garde son tableau
 *  (une page de plus ne redessine que la dernière ligne). */
export function useGridLines<C>(cards: readonly C[], columns: number): GridLineOf<C>[] {
  const previous = useRef<GridLineOf<C>[]>([]);
  return useMemo(() => {
    const lines: GridLineOf<C>[] = [];
    for (let start = 0; start < cards.length; start += columns) {
      const slice = cards.slice(start, start + columns);
      const old = previous.current[lines.length];
      const same = old && old.start === start && old.cards.length === slice.length && old.cards.every((card, i) => card === slice[i]);
      lines.push(same ? old : { start, cards: slice });
    }
    previous.current = lines;
    return lines;
  }, [cards, columns]);
}
