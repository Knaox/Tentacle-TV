import { memo, useLayoutEffect, type ReactNode } from "react";
import type { StyleProp, ViewStyle } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue, withDelay, withSpring } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { MOTION_ENABLED, springOf } from "../../motion/motion";
import { FOCUS_SCALES } from "../../render/focusScale";

/**
 * UNE PAGE QUI ARRIVE : ses morceaux montent l'un après l'autre (`rank`), 34
 * points, en 42 ms de décalage. Une fois en place, plus rien ne bouge. Sur
 * Android TV — un fondu ou un glissement, jamais les deux —, ils sont déjà là.
 */
const FROM = 34;
const FIRST_MS = 60;
const STEP_MS = 42;
const SPRING = springOf(TV_MOTION.spring.scroll);

export const Rise = memo(function Rise({ rank, first = FIRST_MS, style, children }: {
  rank: number;
  /** Ce qu'attend le premier morceau. */
  first?: number;
  style?: StyleProp<ViewStyle>;
  children: ReactNode;
}) {
  const still = useReducedMotion() || !MOTION_ENABLED || !FOCUS_SCALES;
  const p = useSharedValue(still ? 1 : 0);
  useLayoutEffect(() => {
    if (!still) p.value = withDelay(first + rank * STEP_MS, withSpring(1, SPRING));
    // Une seule arrivée : au montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const rise = useAnimatedStyle(() => ({ opacity: Math.min(1, p.value), transform: [{ translateY: FROM * (1 - p.value) }] }));
  return <Animated.View pointerEvents="box-none" style={[style, rise]}>{children}</Animated.View>;
});
