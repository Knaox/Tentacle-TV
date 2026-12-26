import { memo } from "react";
import { StyleSheet, type ColorValue, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedProps, useAnimatedStyle } from "react-native-reanimated";
import { LinearGradient } from "expo-linear-gradient";

import { useSkin, type Role } from "../theme";
import { gradientOf, PAINTS_BACKGROUND } from "../theme/gradient";
import { colorNow, fade } from "../theme/mix";
import { useColorSource } from "../theme/SkinProvider";

const NativeGradient = Animated.createAnimatedComponent(LinearGradient);
type Colors = readonly [ColorValue, ColorValue, ...ColorValue[]];
/** Remplacées dès le premier rendu par les props animées : `colors` est obligatoire pour le composant. */
const NOTHING: Colors = ["transparent", "transparent"];
/** `useAnimatedProps` et `useAnimatedStyle` rendent la même poignée ; seul l'endroit où on la pose diffère. */
const useGradient = (PAINTS_BACKGROUND ? useAnimatedStyle : useAnimatedProps) as typeof useAnimatedStyle;

interface PaintProps {
  /** La poignée animée (`gradientOf`). */
  paint: object;
  at?: readonly [number, number, ...number[]];
  start: { x: number; y: number };
  end: { x: number; y: number };
  style?: StyleProp<ViewStyle>;
}

function Paint({ paint, at, start, end, style }: PaintProps) {
  if (PAINTS_BACKGROUND) return <Animated.View pointerEvents="none" style={[style, paint]} />;
  return <NativeGradient pointerEvents="none" colors={NOTHING} locations={at} animatedProps={paint as never} start={start} end={end} style={style} />;
}

/** Le dégradé des gestes principaux : du thème à la couleur du film, en cinq arrêts. */
export const ActionGradient = memo(function ActionGradient({ style }: { style?: StyleProp<ViewStyle> }) {
  const { styles } = useSkin();
  return <Paint paint={styles.action} start={ACTION_START} end={ACTION_END} style={[StyleSheet.absoluteFill, style]} />;
});
const ACTION_START = { x: 0, y: 0.35 };
const ACTION_END = { x: 1, y: 0.65 };

interface FadeProps {
  role: Role;
  /** L'opacité de la couleur à chaque arrêt, de haut en bas (ou de gauche à droite). */
  alphas: readonly [number, number, ...number[]];
  at: readonly [number, number, ...number[]];
  horizontal?: boolean;
  style?: StyleProp<ViewStyle>;
}

/** Une couleur de la peau qui s'efface : le bas d'une image, le haut d'une page qui défile. */
export const SkinFade = memo(function SkinFade({ role, alphas, at, horizontal = false, style }: FadeProps) {
  const { now, from, was, turn, index, rest } = useColorSource(role);
  const paint = useGradient(() => {
    "worklet"; // Dit à la main : le transformateur ne reconnaît que les crochets appelés par leur vrai nom.
    const color = _WORKLET ? colorNow(now.value, from.value, was.value, turn.value, index) : rest();
    return gradientOf(alphas.map((alpha) => fade(color, alpha)), at, horizontal ? 90 : 180) as object;
  });
  return <Paint paint={paint} at={at} start={horizontal ? LEFT : TOP} end={horizontal ? RIGHT : BOTTOM} style={style} />;
});
const TOP = { x: 0.5, y: 0 };
const BOTTOM = { x: 0.5, y: 1 };
const LEFT = { x: 0, y: 0.5 };
const RIGHT = { x: 1, y: 0.5 };
