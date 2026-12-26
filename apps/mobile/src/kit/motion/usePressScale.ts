/** L'enfoncement de ce qui se touche, pour une pièce qui n'est pas un `Press` du kit : dès que le doigt se pose. */
import { useCallback } from "react";
import { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { TIME, timeTo } from "./springs";

export function usePressScale(scale = 0.965) {
  const held = useSharedValue(0);
  const style = useAnimatedStyle(() => ({ transform: [{ scale: 1 - held.value * (1 - scale) }] }), [scale]);
  const onPressIn = useCallback(() => { held.value = timeTo(1, 110); }, [held]);
  const onPressOut = useCallback(() => { held.value = timeTo(0, TIME.press + 40); }, [held]);
  return { style, onPressIn, onPressOut };
}
