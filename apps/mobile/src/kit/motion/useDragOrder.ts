/**
 * Ranger une liste au doigt : la poignée tient la ligne, les autres s'écartent d'un ressort, l'ordre ne se dit
 * qu'une fois la ligne posée. Des lignes de même hauteur ; la liste reste une simple colonne.
 *
 *   const order = useDragOrder({ count: rows.length, rowHeight: 60, onMove });
 *   {rows.map((row, i) => <OrderRow key={row.id} drag={order.row(i)} lifted={order.lifted === i} …>)}
 */
import { useCallback, useMemo, useState } from "react";
import { Gesture, type PanGesture } from "react-native-gesture-handler";
import { runOnJS, useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { haptic } from "@/utils/haptics";
import { orderShift, orderTarget } from "./rowRules";
import { springTo } from "./springs";

interface DragOrderOptions {
  count: number;
  rowHeight: number;
  /** La ligne `from` se pose à la place `to`. Rangez votre liste dans cet appel : elle ne sautera pas. */
  onMove: (from: number, to: number) => void;
}

export interface DragOrder {
  held: SharedValue<number>;
  target: SharedValue<number>;
  y: SharedValue<number>;
  rowHeight: number;
  count: number;
  lifted: number | null;
  lift: (index: number | null) => void;
  drop: (from: number, to: number) => void;
}

export function useDragOrder({ count, rowHeight, onMove }: DragOrderOptions): DragOrder {
  const held = useSharedValue(-1);
  const target = useSharedValue(-1);
  const y = useSharedValue(0);
  const [lifted, setLifted] = useState<number | null>(null);

  const lift = useCallback((index: number | null) => {
    if (index !== null) haptic("longPress");
    setLifted(index);
  }, []);
  const drop = useCallback((from: number, to: number) => {
    setLifted(null);
    if (from !== to) {
      haptic("commit");
      onMove(from, to);
    }
    // La liste est déjà dans son nouvel ordre : les écarts tombent dans la même image.
    held.value = -1;
    target.value = -1;
    y.value = 0;
  }, [onMove, held, target, y]);

  return useMemo(() => ({ held, target, y, rowHeight, count, lifted, lift, drop }), [held, target, y, rowHeight, count, lifted, lift, drop]);
}

/** Une ligne de cette liste : le geste de sa poignée, et son mouvement. À appeler DANS le composant de la ligne. */
export function useDragOrderRow(order: DragOrder, index: number): { gesture: PanGesture; style: ReturnType<typeof useAnimatedStyle> } {
  const { held, target, y, rowHeight, count, lift, drop } = order;
  const gesture = useMemo(() => Gesture.Pan()
    .activateAfterLongPress(120)
    .onStart(() => {
      held.value = index;
      target.value = index;
      y.value = 0;
      runOnJS(lift)(index);
    })
    .onUpdate((event) => {
      y.value = event.translationY;
      const next = orderTarget(index, event.translationY, rowHeight, count);
      if (next !== target.value) {
        target.value = next;
        runOnJS(haptic)("select");
      }
    })
    .onEnd((event) => {
      const to = target.value;
      y.value = springTo((to - index) * rowHeight, "row", {
        velocity: event.velocityY, precision: 0.5, onDone: () => { runOnJS(drop)(index, to); },
      });
    })
    .onFinalize((_event, success) => {
      if (!success && held.value === index) runOnJS(drop)(index, index);
    }), [index, held, target, y, rowHeight, count, lift, drop]);

  const style = useAnimatedStyle(() => {
    if (held.value < 0) return { zIndex: 0, transform: [{ translateY: 0 }] };
    if (held.value === index) return { zIndex: 3, transform: [{ translateY: y.value }] };
    return { zIndex: 0, transform: [{ translateY: springTo(orderShift(index, held.value, target.value, rowHeight), "row", { precision: 0.5 }) }] };
  }, [index, rowHeight]);
  return { gesture, style };
}
