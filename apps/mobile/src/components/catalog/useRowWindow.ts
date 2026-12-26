/**
 * LES RANGÉES À MONTER d'une page qui défile : celles qui approchent de l'écran. Le défilement se lit sur le fil
 * d'interface ; React n'apprend que les rangées qui entrent, par pas de deux.
 */
import { useCallback, useState } from "react";
import type { LayoutChangeEvent } from "react-native";
import { runOnJS, useAnimatedReaction, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useKitSize } from "@/kit";
import { rowsAt, type Rows } from "./wallKeys";

/** Il reste moins de tant d'écrans : on demande la suite. */
const AHEAD = 1.5;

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
  const show = useCallback((from: number, to: number) => setRows((was) => (was.from === from && was.to === to ? was : { from, to })), []);
  useAnimatedReaction(
    () => rowsAt(scrollY.value, top.value, height, row, count),
    (next, was) => {
      if (was && was.from === next.from && was.to === next.to) return;
      runOnJS(show)(next.from, next.to);
      if (onEnd && next.to >= count - Math.ceil((height * AHEAD) / row)) runOnJS(onEnd)();
    },
    [height, row, count, onEnd],
  );
  const onLayout = useCallback((event: LayoutChangeEvent) => { top.value = event.nativeEvent.layout.y; }, [top]);
  return { from: Math.min(rows.from, count), to: Math.min(rows.to, count), onLayout };
}
