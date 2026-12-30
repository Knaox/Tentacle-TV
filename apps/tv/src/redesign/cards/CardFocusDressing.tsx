import { memo, useCallback, useEffect, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withDelay, withTiming, type SharedValue } from "react-native-reanimated";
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
 * traverse l'image de gauche à droite en 850 ms, une seule fois. Posé dans un
 * cadre qui rogne, ou rogné par lui-même (`radius`) ; monté au focus, démonté
 * avec lui : rien au repos.
 *
 * `pass` : son passage, quand il est tenu ailleurs (`useSheenPass`) — l'affiche
 * d'une carte et la carte qui s'ouvre partagent la même lumière.
 */
export const FocusSheen = memo(function FocusSheen({ width, height, radius, pass }: { width: number; height: number; radius?: number; pass?: SharedValue<number> }) {
  const reduced = useReducedMotion();
  if (!FOCUS_SCALES || reduced) return null;
  const band = pass ? <SheenBand width={width} height={height} pass={pass} /> : <OwnSheen width={width} height={height} />;
  if (radius === undefined) return band;
  return <View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.clip, { borderRadius: radius }]}>{band}</View>;
});

function OwnSheen({ width, height }: { width: number; height: number }) {
  return <SheenBand width={width} height={height} pass={useSheenPass(true)} />;
}

/** Le passage de la lumière, de 0 à 1 : il repart à chaque prise de focus. */
export function useSheenPass(focused: boolean): SharedValue<number> {
  const pass = useSharedValue(0);
  useEffect(() => {
    if (!FOCUS_SCALES || !focused) return;
    pass.value = 0;
    pass.value = withDelay(SHEEN.delayMs, withTiming(1, { duration: SHEEN.ms, easing: SHEEN_EASE }));
  }, [focused, pass]);
  return pass;
}

function SheenBand({ width, height, pass }: { width: number; height: number; pass: SharedValue<number> }) {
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
  clip: { overflow: "hidden", borderCurve: "circular" },
});
