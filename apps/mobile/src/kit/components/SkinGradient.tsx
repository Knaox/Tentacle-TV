import { memo } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";

import { useSkin, type Role } from "../theme";
import { gradientOf } from "../theme/gradient";
import { colorNow, fade } from "../theme/mix";
import { useColorSource } from "../theme/SkinProvider";

/** Le dégradé des gestes principaux : du thème à la couleur du film, en cinq arrêts. */
export const ActionGradient = memo(function ActionGradient({ style }: { style?: StyleProp<ViewStyle> }) {
  const { styles } = useSkin();
  return <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, style, styles.action]} />;
});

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
  const paint = useAnimatedStyle(() => {
    const color = _WORKLET ? colorNow(now.value, from.value, was.value, turn.value, index) : rest();
    return gradientOf(alphas.map((alpha) => fade(color, alpha)), at, horizontal ? 90 : 180) as object;
  }, [now, from, was, turn, index, rest, alphas, at, horizontal]);
  return <Animated.View pointerEvents="none" style={[style, paint]} />;
});
