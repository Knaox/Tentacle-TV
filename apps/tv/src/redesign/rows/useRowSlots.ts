import { useCallback, useEffect, useRef, useState } from "react";
import { rowSlotCount, rowSlotsAnchor, rowSlotsAt, slotOf, type RowSlots } from "@tentacle-tv/tv-core";

/**
 * Les cartes qu'une rangée recyclée monte (tv-core `cards/rowSlots`), et la vue
 * que chacune occupe : un pas du focus fait glisser la fenêtre d'une carte, donc
 * change le titre d'une vue. Une liste neuve garde la fenêtre sur le titre
 * qu'elle montrait ; une autre RANGÉE (`row`, une page qui recycle les siennes) repart de son début.
 * `initial` : la carte sur laquelle la rangée s'ouvre.
 */
interface State {
  row: string;
  ids: readonly { id: string }[];
  head: number;
  slots: RowSlots;
}

export interface RowSlotsModel {
  /** Les rangs à rendre, `limit` au plus (l'échelonnement). */
  indexes: number[];
  /** La vue d'un rang : à prendre pour clé. */
  slot: (index: number) => number;
  /** La carte `index` se pose au retrait : la fenêtre la suit à l'image suivante. Stable. */
  goTo: (index: number, id: string) => void;
  /** La rangée revient à son début, tout de suite : on va y poser le focus. Stable. */
  rewind: () => void;
}

export function useRowSlots(row: string, cards: readonly { id: string }[], head: number, limit: number, initial = 0): RowSlotsModel {
  const held = useRef<{ at: number; id: string | null }>({ at: initial, id: cards[initial]?.id ?? null });
  const [kept, setState] = useState<State>(() => ({ row, ids: cards, head, slots: rowSlotsAt(null, initial, head, cards.length) }));
  let state = kept;
  if (state.ids !== cards || state.head !== head || state.row !== row) {
    // Une autre rangée dans les mêmes vues : elle part de son début.
    if (state.row !== row) held.current = { at: 0, id: null };
    held.current.at = rowSlotsAnchor(held.current.at, held.current.id, cards);
    state = { row, ids: cards, head, slots: rowSlotsAt(state.slots, held.current.at, head, cards.length) };
    setState(state);
  }
  const follow = useCallback(() => {
    setState((now) => {
      const slots = rowSlotsAt(now.slots, held.current.at, now.head, now.ids.length);
      return slots === now.slots ? now : { ...now, slots };
    });
  }, []);
  // Une seule fois par image, au rang du moment : un fil JavaScript en retard sur la flèche
  // rattrape d'un coup le focus, sans rendre les cartes qu'il a déjà dépassées.
  const frame = useRef<number | null>(null);
  const cancel = useCallback(() => {
    if (frame.current !== null) cancelAnimationFrame(frame.current);
    frame.current = null;
  }, []);
  useEffect(() => cancel, [cancel]);
  const goTo = useCallback((at: number, id: string) => {
    held.current = { at, id };
    frame.current ??= requestAnimationFrame(() => {
      frame.current = null;
      follow();
    });
  }, [follow]);
  const rewind = useCallback(() => {
    held.current = { at: 0, id: null };
    cancel();
    follow();
  }, [cancel, follow]);
  const { start, end } = state.slots;
  const count = rowSlotCount(head, cards.length);
  return {
    indexes: Array.from({ length: Math.max(0, Math.min(end, start + limit) - start) }, (_, i) => start + i),
    slot: (index) => slotOf(index, count),
    goTo,
    rewind,
  };
}

/** Au plus un évènement de défilement par ce délai : React Native en envoie un par image, écouté ou non. */
export const SILENT_SCROLL_MS = 1_000;
