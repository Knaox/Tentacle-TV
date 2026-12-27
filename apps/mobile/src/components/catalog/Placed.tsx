/** Une pièce posée à sa place sur un mur ou dans une longue liste : elle y VOLE quand l'ordre change. */
import { useEffect, useRef, type ReactNode } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { springTo } from "@/kit/motion";

interface PlacedProps {
  x?: number;
  y: number;
  /** Change quand la grille se refait (rotation) : on y est, on n'y vole pas. */
  epoch: number;
  style?: StyleProp<ViewStyle>;
  children: ReactNode;
}

export function Placed({ x = 0, y, epoch, style, children }: PlacedProps) {
  const left = useSharedValue(x);
  const top = useSharedValue(y);
  const at = useRef({ x, y, epoch });
  useEffect(() => {
    const was = at.current;
    at.current = { x, y, epoch };
    if (was.x === x && was.y === y) return;
    const jump = was.epoch !== epoch;
    left.value = jump ? x : springTo(x, "carry", { precision: 0.3 });
    top.value = jump ? y : springTo(y, "carry", { precision: 0.3 });
  }, [x, y, epoch, left, top]);
  const place = useAnimatedStyle(() => ({ transform: [{ translateX: left.value }, { translateY: top.value }] }));
  return <Animated.View style={[st.placed, style, place]}>{children}</Animated.View>;
}

/** Change de nombre quand `key` change : une grille qui se refait n'est pas une grille qui se range. */
export function useEpoch(key: string): number {
  const was = useRef({ key, epoch: 0 });
  if (was.current.key !== key) was.current = { key, epoch: was.current.epoch + 1 };
  return was.current.epoch;
}

const st = StyleSheet.create({ placed: { position: "absolute", left: 0, top: 0 } });
