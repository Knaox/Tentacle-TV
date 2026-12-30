import { useLayoutEffect } from "react";
import { runOnUI, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useCalm } from "../../motion/calm";
import { motionTo, type MotionPreset } from "../../motion/motion";
import { panelEdges } from "./panelLayout";

/**
 * Les frontières des portraits, en mouvement : chacune glisse de là où elle
 * EST vers sa nouvelle place — un focus qui file repart de l'image affichée,
 * jamais d'un état à demi joué. Sur le fil d'interface, sans mise en page.
 */
export interface PanelEdges {
  from: SharedValue<number[]>;
  to: SharedValue<number[]>;
  progress: SharedValue<number>;
}

export function usePanelEdges(count: number, lit: number | null, whole: boolean): PanelEdges {
  const reduced = useCalm();
  const first = panelEdges(count, lit, whole);
  const from = useSharedValue(first);
  const to = useSharedValue(first);
  const progress = useSharedValue(1);
  const preset: MotionPreset = whole ? "advance" : "panel";
  useLayoutEffect(() => {
    runOnUI((goal: number[], motion: MotionPreset, instant: boolean) => {
      "worklet";
      const p = progress.value;
      const start = from.value;
      const end = to.value;
      from.value = goal.map((edge, i) => (i < end.length ? start[i] + (end[i] - start[i]) * p : edge));
      to.value = goal;
      progress.value = 0;
      progress.value = motionTo(1, motion, instant);
    })(panelEdges(count, lit, whole), preset, reduced);
  }, [count, lit, whole, preset, reduced, from, to, progress]);
  return { from, to, progress };
}

/** La frontière `index`, à cet instant. */
export function edgeAt(edges: PanelEdges, index: number): number {
  "worklet";
  const start = edges.from.value[index] ?? 0;
  const end = edges.to.value[index] ?? start;
  return start + (end - start) * edges.progress.value;
}
