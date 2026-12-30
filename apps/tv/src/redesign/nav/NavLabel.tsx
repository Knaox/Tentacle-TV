import { memo, type ReactNode } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { RENDER } from "../render/renderProfile";
import { springAt } from "../motion/spring";
import { useNavFrame } from "./navFrame";

/**
 * Un libellé de la barre : il paraît avec le panneau et s'efface avec lui. Sur
 * Apple TV, chacun arrive de la gauche à son tour, de haut en bas (`rank`,
 * `js/focus.js` : 26 points, 16 ms d'écart) ; ailleurs, le fondu seul.
 */
const FROM = -26;
const STEP_MS = 16;
const { response, dampingFraction } = TV_MOTION.spring.page;

export const NavLabel = memo(function NavLabel({ rank, style, children }: { rank: number; style?: StyleProp<ViewStyle>; children: ReactNode }) {
  const { openness, clock } = useNavFrame();
  const late = Math.min(rank, 15) * STEP_MS;
  const arrive = useAnimatedStyle(() => {
    const opacity = Math.min(1, openness.value * 1.25);
    if (!RENDER.travel) return { opacity };
    const at = springAt(clock.value - late, response, dampingFraction);
    return { opacity: opacity * at, transform: [{ translateX: FROM * (1 - at) }] };
  });
  return <Animated.View needsOffscreenAlphaCompositing={false} style={[styles.label, style, arrive]}>{children}</Animated.View>;
});

const styles = StyleSheet.create({
  label: { position: "absolute", top: 0, bottom: 0, flexDirection: "row", alignItems: "center" },
});
