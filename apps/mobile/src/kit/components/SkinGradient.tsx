import { memo } from "react";
import { StyleSheet, type ColorValue, type StyleProp, type ViewStyle } from "react-native";
import Animated, { processColor, useAnimatedProps } from "react-native-reanimated";
import { LinearGradient } from "expo-linear-gradient";

import { useSkin, type Role } from "../theme";
import { fade, toCss } from "../theme/mix";
import { useColorSource } from "../theme/SkinProvider";

const AnimatedGradient = Animated.createAnimatedComponent(LinearGradient);
type Colors = readonly [ColorValue, ColorValue, ...ColorValue[]];
/** Remplacées dès le premier rendu par les props animées : `colors` est obligatoire pour le composant. */
const NOTHING: Colors = ["transparent", "transparent"];

/** Le dégradé des gestes principaux : du thème à la couleur du film, en cinq arrêts, un rien incliné (100°). */
export const ActionGradient = memo(function ActionGradient({ style }: { style?: StyleProp<ViewStyle> }) {
  const { styles } = useSkin();
  return (
    <AnimatedGradient
      pointerEvents="none"
      colors={NOTHING}
      animatedProps={styles.action as { colors: unknown } as never}
      start={ACTION_START}
      end={ACTION_END}
      style={[StyleSheet.absoluteFill, style]}
    />
  );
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
export const SkinFade = memo(function SkinFade({ role, alphas, at, horizontal, style }: FadeProps) {
  const { now, from, index, rest } = useColorSource(role);
  const animated = useAnimatedProps(() => {
    const color = _WORKLET ? now.value[from.value + index] : rest();
    return { colors: alphas.map((alpha) => (_WORKLET ? processColor(fade(color, alpha)) : toCss(fade(color, alpha)))) } as never;
  });
  return (
    <AnimatedGradient
      pointerEvents="none"
      colors={NOTHING}
      locations={at}
      animatedProps={animated}
      start={horizontal ? LEFT : TOP}
      end={horizontal ? RIGHT : BOTTOM}
      style={style}
    />
  );
});
const TOP = { x: 0.5, y: 0 };
const BOTTOM = { x: 0.5, y: 1 };
const LEFT = { x: 0, y: 0.5 };
const RIGHT = { x: 1, y: 0.5 };
