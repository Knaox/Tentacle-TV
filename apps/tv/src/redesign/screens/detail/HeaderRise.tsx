import { memo, type ReactNode } from "react";
import type { StyleProp, ViewStyle } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { useEntrance } from "../../motion/useMotion";
import { SWAP_FLOOR } from "../../motion/useSwap";

/**
 * L'arrivée de l'en-tête : ses morceaux montent l'un après l'autre — le
 * titre, les faits, le résumé, les actions —, une fois, juste après l'image,
 * qui se pose la première. Transform et opacité seulement ; sans mouvement,
 * tout est en place d'emblée.
 *
 * L'opacité ne descend jamais à 0 (`SWAP_FLOOR`) : tvOS tiendrait pour
 * cachés les boutons que l'entrée de la page focalise aussitôt.
 */

const STEP_MS = 42;
const DISTANCE = 34;

export const HeaderRise = memo(function HeaderRise({
  index,
  style,
  children,
}: {
  /** Son rang dans l'arrivée, de haut en bas. */
  index: number;
  style?: StyleProp<ViewStyle>;
  children: ReactNode;
}) {
  const progress = useEntrance("page", TV_MOTION.page.enterDelayMs + index * STEP_MS);
  const rise = useAnimatedStyle(() => ({
    opacity: Math.max(SWAP_FLOOR, progress.value),
    transform: [{ translateY: DISTANCE * (1 - progress.value) }],
  }));
  return <Animated.View style={[style, rise]}>{children}</Animated.View>;
});
