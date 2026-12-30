import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import type { OpenCardMetrics } from "@tentacle-tv/tv-core";
import { FOCUS_WHITE } from "../skin/skin";

/**
 * Le CADRE BLANC d'une carte qui s'ouvre : celui de `FocusFrame` (5 points, à
 * 5 points de l'image), dont le bord droit s'écarte avec elle. Quatre morceaux
 * — deux bouts arrondis, deux traits — et des transformations seulement : ni
 * largeur animée, ni arrondi déformé. `open` : 0, l'affiche ; 1, la carte
 * ouverte.
 */
const LINE = 5;
const OUT = 10;

export const OpenFrame = memo(function OpenFrame({ metrics, open }: { metrics: OpenCardMetrics; open: SharedValue<number> }) {
  const { height, posterWidth, openWidth, openRadius } = metrics;
  const radius = openRadius + OUT;
  const delta = openWidth - posterWidth;
  // Les traits se chevauchent d'un point avec les bouts : jamais de jour entre eux.
  const bar = posterWidth + 2 * OUT - 2 * radius + 2;
  const slide = useAnimatedStyle(() => ({ transform: [{ translateX: delta * open.value }] }));
  const stretch = useAnimatedStyle(() => ({ transform: [{ scaleX: (bar + delta * open.value) / bar }] }));
  const end = { width: radius, height: height + 2 * OUT };
  const line = { left: radius - OUT - 1, width: bar };
  return (
    <View pointerEvents="none" style={StyleSheet.absoluteFill}>
      <View style={[styles.end, styles.left, end, { borderTopLeftRadius: radius, borderBottomLeftRadius: radius }]} />
      <Animated.View style={[styles.line, line, { top: -OUT }, stretch]} />
      <Animated.View style={[styles.line, line, { top: height + OUT - LINE }, stretch]} />
      <Animated.View style={[styles.end, styles.right, end, { left: posterWidth + OUT - radius, borderTopRightRadius: radius, borderBottomRightRadius: radius }, slide]} />
    </View>
  );
});

const styles = StyleSheet.create({
  end: { position: "absolute", top: -OUT, borderCurve: "circular", borderColor: FOCUS_WHITE, borderTopWidth: LINE, borderBottomWidth: LINE },
  left: { left: -OUT, borderLeftWidth: LINE },
  right: { borderRightWidth: LINE },
  line: { position: "absolute", height: LINE, backgroundColor: FOCUS_WHITE, transformOrigin: "0% 50%" },
});
