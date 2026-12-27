/**
 * L'IMAGE QUI REPREND SES COULEURS : grise tant que rien n'est là, elle les reprend de bas en haut, un trait vif à la
 * frontière. UNE seule image : ce qui manque est un voile posé dessus, qui lui ôte sa couleur et un peu de sa lumière.
 * Il ne change que de place, d'un pour cent à la fois.
 */
import { memo, useEffect, useState } from "react";
import { StyleSheet, View, type LayoutChangeEvent } from "react-native";
import Animated, { Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withTiming } from "react-native-reanimated";
import { useSkin } from "@/kit";

const RISE = { duration: 900, easing: Easing.bezier(0.23, 1, 0.32, 1) };

/** À poser dans une `Picture`, au-dessus de l'image. `share` : la part de couleurs, de 0 à 1. */
export const ColorTide = memo(function ColorTide({ share }: { share: number }) {
  const { styles } = useSkin();
  const still = useReducedMotion();
  const [height, setHeight] = useState(0);
  const part = Math.min(1, Math.max(0, share));
  const level = useSharedValue(part);
  useEffect(() => { level.value = still ? part : withTiming(part, RISE); }, [part, level, still]);
  const veil = useAnimatedStyle(() => ({ transform: [{ translateY: -level.value * height }] }), [height]);
  if (part >= 1) return null;
  return (
    <View pointerEvents="none" style={st.frame} onLayout={(event: LayoutChangeEvent) => setHeight(event.nativeEvent.layout.height)}>
      <Animated.View style={[st.veil, veil]}>
        <View style={st.gray} />
        <View style={st.shade} />
      </Animated.View>
      {part > 0 && height > 0 ? <Animated.View style={[st.edge, { top: height - 1.5 }, veil, styles.fill.key]} /> : null}
    </View>
  );
});

const st = StyleSheet.create({
  frame: { ...StyleSheet.absoluteFillObject, overflow: "hidden" },
  veil: StyleSheet.absoluteFillObject,
  // La saturation d'un gris, posée sur l'image : ses formes et sa lumière restent, ses couleurs s'en vont.
  gray: { ...StyleSheet.absoluteFillObject, backgroundColor: "#808080", mixBlendMode: "saturation" },
  shade: { ...StyleSheet.absoluteFillObject, backgroundColor: "rgba(12, 10, 16, 0.4)" },
  edge: { position: "absolute", left: 0, right: 0, height: 3 },
});
