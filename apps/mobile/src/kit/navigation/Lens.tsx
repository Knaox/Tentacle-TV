/**
 * L'image d'origine, posée sur la page au départ : c'est elle qui grandit, la page paraît dessous avant la
 * moitié du chemin. Au retour, elle revient couvrir la page qui se range. Même cadrage que la carte.
 */
import { StyleSheet } from "react-native";
import { Image } from "expo-image";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import type { MotionEntry } from "./motionEntry";
import { zoomFrame, type Stage } from "./zoomGeometry";

export function Lens({ entry, stage }: { entry: MotionEntry; stage: Stage }) {
  const { p, rect, settled, how, hold, radius, image, aspect } = entry;
  const style = useAnimatedStyle(() => ({
    opacity: Math.max(hold.value, settled.value === 1 || how.value !== "zoom" ? 0 : zoomFrame(p.value, rect.value, radius, 0, 0, stage).lens),
    // Rangée dans une autre carte, d'une autre forme : une échelle, jamais une hauteur animée.
    transform: [{ scaleY: rect.value.h / rect.value.w / aspect }],
  }), [stage, radius, aspect]);
  if (!image) return null;
  return (
    <Animated.View pointerEvents="none" style={[styles.lens, { width: stage.width, height: stage.width * aspect }, style]}>
      <Image source={image} style={StyleSheet.absoluteFill} contentFit="cover" transition={0} priority="high" cachePolicy="memory-disk" />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  lens: { position: "absolute", left: 0, top: 0, transformOrigin: "50% 0%" },
});
