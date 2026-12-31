import { useCallback, useEffect, useRef, useState } from "react";
import { PAGE_SLOT_COUNT, pageSlotsAt, rankOfSlot } from "@tentacle-tv/tv-core";

/**
 * Les rangées (ou les lignes) qu'une page recyclée monte, et la place de chacune
 * (tv-core `cards/pageSlots`), sur Android TV.
 *
 * `follow` suit le focus UNE fois par image, au rang du moment : un fil JavaScript en
 * retard sur la flèche rattrape d'un coup le focus, sans rendre ce qu'il a déjà dépassé.
 */
export interface PageSlotsModel {
  /** Le rang de chaque place, dans l'ordre des places ; `null` : la place est vide. À rendre dans CET ordre, clé par
   *  place : dans celui des rangs, React déplacerait les vues, et la focalisée perdrait le focus. */
  ranks: (number | null)[];
  /** Le focus est sur la rangée `rank`. Stable. */
  follow: (rank: number) => void;
}

export function usePageSlots(total: number): PageSlotsModel {
  const at = useRef(-1);
  const live = useRef(total);
  live.current = total;
  const [followed, setSlots] = useState(() => pageSlotsAt(null, -1, total));
  const frame = useRef<number | null>(null);
  useEffect(() => () => {
    if (frame.current !== null) cancelAnimationFrame(frame.current);
    frame.current = null;
  }, []);
  const follow = useCallback((rank: number) => {
    at.current = rank;
    frame.current ??= requestAnimationFrame(() => {
      frame.current = null;
      setSlots((before) => pageSlotsAt(before, at.current, live.current));
    });
  }, []);
  // La liste a raccourci ou grandi (un filtre, un autre rangement) : la fenêtre suit, sans attendre le focus.
  const { start, end } = pageSlotsAt(followed, Math.min(at.current, total - 1), total);
  const ranks = Array.from({ length: Math.min(PAGE_SLOT_COUNT, total) }, (_, slot) => {
    const rank = rankOfSlot(slot, start);
    return rank < end ? rank : null;
  });
  return { ranks, follow };
}
