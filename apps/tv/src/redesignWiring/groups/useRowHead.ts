import { useCallback, useMemo, useState } from "react";
import type { MediaItem } from "@tentacle-tv/shared";
import { NATIVE_RING } from "../../redesign/focus/nativeRing";
import { GHOST_CARDS } from "../../redesign/openRow/ghostCards";

/**
 * Ce qu'une rangée de bibliothèque ou de liste construit de ses titres. Android TV :
 * de quoi remplir l'écran, tant qu'on ne l'a pas parcourue — une flèche tenue vers le
 * bas traverse des rangées de vingt-quatre titres dont neuf se voient. Le premier pas
 * à droite donne la suite, montée hors de l'écran. Apple TV : tout, comme avant.
 *
 * `touch` : une carte de la rangée prend le focus. Stable tant que la rangée l'est.
 */
const HEAD = GHOST_CARDS.length;

export function useRowHead<T extends Pick<MediaItem, "Id">>(key: string, items: readonly T[]): { head: readonly T[]; touch: (cardId: string) => void } {
  const [walked, setWalked] = useState<string | null>(null);
  const whole = !NATIVE_RING || walked === key || items.length <= HEAD;
  const head = useMemo(() => (whole ? items : items.slice(0, HEAD)), [whole, items]);
  const first = items[0]?.Id;
  const touch = useCallback((cardId: string) => {
    if (NATIVE_RING && cardId !== first) setWalked(key);
  }, [first, key]);
  return { head, touch };
}
