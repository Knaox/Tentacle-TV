import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle, withTiming } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { useCalm } from "../../motion/calm";
import { MOTION_ENABLED } from "../../motion/motion";
import { useSkin } from "../../skin/SkinProvider";

/**
 * Le fond d'une page : un aplat, celui de sa peau, thème compris. Quand la peau
 * change (le premier titre vient d'arriver), sa couleur passe de l'une à l'autre.
 *
 * UNE vue, sans enfant : deux aplats en fondu demandaient au rendu une surface
 * hors écran à la taille de l'écran.
 */
export const Ground = memo(function Ground() {
  const { bg } = useSkin();
  const still = useCalm() || !MOTION_ENABLED;
  const tint = useAnimatedStyle(() => ({ backgroundColor: still ? bg : withTiming(bg, { duration: TV_MOTION.crossfade.ambientMs }) }), [bg, still]);
  return <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, tint]} />;
});
