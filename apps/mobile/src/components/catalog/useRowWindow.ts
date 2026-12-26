/**
 * LES RANGÉES À MONTER d'une page qui défile : celles qui approchent de l'écran. Le défilement se lit sur le fil
 * d'interface ; React n'apprend que les rangées qui entrent, par pas de deux.
 *
 * Un dessin à la fois : pendant que React en monte un, le défilement ne met rien en file, il retient où il en est. Le
 * dessin posé, c'est ce DERNIER endroit qui part. Et un saut (plus rien de commun avec ce qui est monté) attend que le
 * mouvement se pose : les emplacements (`WallGhosts`) tiennent l'écran, rien ne se monte pour être aussitôt dépassé.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import type { LayoutChangeEvent } from "react-native";
import { runOnJS, runOnUI, useAnimatedReaction, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useKitSize } from "@/kit";
import { rowsAt, type Rows } from "./wallKeys";

/** Il reste moins de tant d'écrans : on demande la suite. */
const AHEAD = 1.5;
/** Un saut est posé quand il n'a plus bougé depuis tant. */
const LANDED_MS = 70;

/** Plus rien de commun. */
function apart(a: Rows, b: Rows): boolean {
  "worklet";
  return a.from >= b.to || b.from >= a.to;
}

export interface RowWindow extends Rows {
  /** À poser sur la boîte des rangées, ENFANT DIRECT de ce qui défile : sa place dans la page. */
  onLayout: (event: LayoutChangeEvent) => void;
}

export function useRowWindow({ scrollY, row, count, top: outer, onEnd }: {
  scrollY: SharedValue<number>;
  /** La hauteur d'une rangée, son écart compris. */
  row: number;
  count: number;
  /** Où commence la boîte dans la page, si l'appelant veut le savoir aussi. */
  top?: SharedValue<number>;
  onEnd?: () => void;
}): RowWindow {
  const { height } = useKitSize();
  const own = useSharedValue(0);
  const top = outer ?? own;
  // Le premier rendu ne connaît pas encore sa place : ce qui tient dans un écran suffit.
  const [rows, setRows] = useState<Rows>(() => rowsAt(0, 0, height, row, count));
  // Un objet neuf à chaque fois : l'effet qui suit doit passer, même quand les rangées sont les mêmes.
  const show = useCallback((from: number, to: number) => setRows({ from, to }), []);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const land = useCallback((from: number, to: number) => {
    clearTimeout(timer.current);
    timer.current = setTimeout(() => setRows({ from, to }), LANDED_MS);
  }, []);
  const latest = useSharedValue<Rows | null>(null);
  /** Les rangées montées. */
  const drawn = useSharedValue<Rows>(rows);
  const drawing = useSharedValue(false);
  useEffect(() => {
    runOnUI(() => {
      "worklet";
      drawn.value = rows;
      drawing.value = false;
      const next = latest.value;
      if (next === null || (next.from === rows.from && next.to === rows.to) || apart(next, rows)) return;
      drawing.value = true;
      runOnJS(show)(next.from, next.to);
    })();
  }, [rows, drawn, drawing, latest, show]);
  useAnimatedReaction(
    () => rowsAt(scrollY.value, top.value, height, row, count),
    (next, was) => {
      if (was && was.from === next.from && was.to === next.to) return;
      latest.value = next;
      if (apart(next, drawn.value)) runOnJS(land)(next.from, next.to);
      else if (!drawing.value) {
        drawing.value = true;
        runOnJS(show)(next.from, next.to);
      }
      if (onEnd && next.to >= count - Math.ceil((height * AHEAD) / row)) runOnJS(onEnd)();
    },
    [height, row, count, onEnd],
  );
  const onLayout = useCallback((event: LayoutChangeEvent) => { top.value = event.nativeEvent.layout.y; }, [top]);
  return { from: Math.min(rows.from, count), to: Math.min(rows.to, count), onLayout };
}
