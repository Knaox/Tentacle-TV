/**
 * REVENIR OÙ L'ON ÉTAIT : une bibliothèque quittée garde sa place, et la retrouve dès que ses titres sont là. Une autre
 * question (un tri, un filtre) repart du haut du mur : ce qu'on lisait n'y est plus.
 */
import { useEffect, useRef } from "react";
import { runOnUI, scrollTo, type SharedValue } from "react-native-reanimated";
import type { useScreenScroll } from "@/kit/navigation";
import { keepPlace, placeOf } from "./libraryMemory";

export function usePlace({ id, remember, scroll, top, sky, titles, whole, asked }: {
  id: string;
  remember: boolean;
  scroll: ReturnType<typeof useScreenScroll>;
  /** Où commence le mur dans la page. */
  top: SharedValue<number>;
  /** Ce que l'en-tête couvre. */
  sky: number;
  /** Combien de titres le mur montre. */
  titles: number;
  /** Il n'en attend plus d'autres. */
  whole: boolean;
  /** La question du mur, écrite ; `null` : pas encore posée. */
  asked: string | null;
}): void {
  const { ref, scrollY } = scroll;
  const back = useRef(remember ? placeOf(id) : null);
  const count = useRef(titles);
  useEffect(() => { count.current = titles; }, [titles]);

  useEffect(() => {
    const was = back.current;
    // Un titre vu entre-temps a pu partir du mur : tout lu, on y va quand même.
    if (!was || titles === 0 || (titles < was.titles && !whole)) return;
    back.current = null;
    if (was.y <= 0) return;
    // La mise en page du mur d'abord : sa hauteur vient d'être posée.
    requestAnimationFrame(() => runOnUI((y: number) => { "worklet"; scrollTo(ref, 0, y, false); })(was.y));
  }, [titles, whole, ref]);

  const question = useRef(asked);
  useEffect(() => {
    if (asked === null || question.current === asked) return;
    const first = question.current === null;
    question.current = asked;
    if (first) return;
    back.current = null;
    runOnUI(() => {
      "worklet";
      const start = Math.max(0, top.value - sky - 8);
      if (scrollY.value > start) scrollTo(ref, 0, start, false);
    })();
  }, [asked, ref, scrollY, top, sky]);

  useEffect(() => () => {
    if (remember) keepPlace(id, { y: scrollY.value, titles: count.current });
  }, [id, remember, scrollY]);
}
