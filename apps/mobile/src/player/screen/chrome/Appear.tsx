import { useEffect, useState, type ReactNode } from "react";
import type { StyleProp, ViewStyle } from "react-native";
import Animated, { runOnJS, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { fadeTo } from "@/kit/motion";

/** Ce qui paraît et s'efface d'un fondu, puis n'existe plus : caché, il ne coûte rien et n'attrape aucun doigt. */
export function Appear({ when, duration = 220, style, children }: { when: boolean; duration?: number; style?: StyleProp<ViewStyle>; children: ReactNode }) {
  const [there, setThere] = useState(when);
  const opacity = useSharedValue(when ? 1 : 0);
  useEffect(() => {
    if (when) {
      setThere(true);
      opacity.value = fadeTo(1, duration);
      return;
    }
    opacity.value = fadeTo(0, duration, (finished) => {
      "worklet";
      if (finished) runOnJS(setThere)(false);
    });
  }, [when, duration, opacity]);
  const fading = useAnimatedStyle(() => ({ opacity: opacity.value }));
  if (!there && !when) return null;
  return <Animated.View pointerEvents={when ? "box-none" : "none"} style={[style, fading]}>{children}</Animated.View>;
}
