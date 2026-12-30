import { memo, useCallback, useEffect, useRef, useState } from "react";
import { StyleSheet } from "react-native";
import Animated, { Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withDelay, withTiming } from "react-native-reanimated";
import { SoftGradient } from "../background/SoftGradient";
import { FOCUS_SCALES } from "../render/focusScale";
import { white } from "../theme/tokens";

/** Vrai pendant le focus et le temps du retour ; `settle` démonte, une fois
 *  l'élément revenu (seulement si le focus n'est pas revenu entre-temps). */
export function useFocusDressing(focused: boolean): [boolean, () => void] {
  const [dressed, setDressed] = useState(focused);
  if (focused && !dressed) setDressed(true);
  const focusedRef = useRef(focused);
  focusedRef.current = focused;
  const settle = useCallback(() => {
    if (!focusedRef.current) setDressed(false);
  }, []);
  return [dressed, settle];
}

/** La lumière qui passe sur l'image visée : une fois, à l'arrivée du focus. */
const SHEEN = { delayMs: 80, ms: 850, opacity: 0.34, tilt: "14deg" } as const;
/** Sa largeur, sa hauteur et sa course, en parts de l'image (`@keyframes lum`). */
const BAND = { width: 0.36, height: 1.5, travel: 1.36 } as const;
const SHEEN_EASE = Easing.bezier(0.3, 0.1, 0.3, 1);
const ACROSS = { start: { x: 0, y: 0.5 }, end: { x: 1, y: 0.5 } };

/**
 * Le REFLET du focus, Apple TV seulement : une bande de lumière inclinée
 * traverse l'image de gauche à droite en 850 ms, une seule fois. Posé dans le
 * cadre qui rogne ; monté au focus, démonté avec lui : rien au repos.
 */
export const FocusSheen = memo(function FocusSheen({ width, height }: { width: number; height: number }) {
  const reduced = useReducedMotion();
  return FOCUS_SCALES && !reduced ? <SheenBand width={width} height={height} /> : null;
});

function SheenBand({ width, height }: { width: number; height: number }) {
  const pass = useSharedValue(0);
  useEffect(() => {
    pass.value = withDelay(SHEEN.delayMs, withTiming(1, { duration: SHEEN.ms, easing: SHEEN_EASE }));
  }, [pass]);
  const travel = width * BAND.travel;
  const slide = useAnimatedStyle(() => ({ transform: [{ translateX: travel * (2 * pass.value - 1) }, { rotate: SHEEN.tilt }] }));
  const band = { width: Math.round(width * BAND.width), height: Math.round(height * BAND.height) };
  const place = { left: (width - band.width) / 2, top: (height - band.height) / 2 };
  return (
    <Animated.View pointerEvents="none" style={[styles.band, band, place, slide]}>
      <SoftGradient width={band.width} height={band.height} colors={[white(0), white(SHEEN.opacity), white(0)]} locations={[0, 0.5, 1]} {...ACROSS} />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  band: { position: "absolute" },
});
