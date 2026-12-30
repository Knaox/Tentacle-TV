import { memo, useLayoutEffect } from "react";
import { StyleSheet } from "react-native";
import Animated, { Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withTiming } from "react-native-reanimated";
import { BrandGradient } from "../../brand/BrandGradient";
import { MOTION_ENABLED } from "../../motion/motion";
import type { Countdown } from "./playerTypes";

/**
 * Le décompte d'un geste qui part tout seul, en une ligne au dégradé qui se
 * REMPLIT sur toute la largeur de son parent. Le décompte est reçu à la
 * seconde : rien ne compte ici, la ligne glisse seulement d'une seconde à la
 * suivante, en `scaleX`, et touche le bout à l'échéance. Animations réduites :
 * elle se pose à la seconde.
 */

const STEP_MS = 1000;

const clamp = (value: number) => Math.min(1, Math.max(0, value));

/** La part écoulée quand il reste `remaining` secondes. */
export function elapsedOf({ remaining, total }: Countdown): number {
  return total > 0 ? clamp(1 - remaining / total) : 0;
}

export const CountdownLine = memo(function CountdownLine({ remaining, total }: Countdown) {
  const reduced = useReducedMotion();
  const glides = !reduced && MOTION_ENABLED;
  const filled = useSharedValue(elapsedOf({ remaining, total }));
  useLayoutEffect(() => {
    filled.value = elapsedOf({ remaining, total });
    if (glides) filled.value = withTiming(elapsedOf({ remaining: remaining - 1, total }), { duration: STEP_MS, easing: Easing.linear });
  }, [glides, remaining, total, filled]);
  const line = useAnimatedStyle(() => ({ transform: [{ scaleX: filled.value }] }));
  return (
    <Animated.View pointerEvents="none" style={[styles.line, line]}>
      <BrandGradient />
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  line: { position: "absolute", left: 0, right: 0, bottom: 0, height: 6, overflow: "hidden", transformOrigin: "left" },
});
