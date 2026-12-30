import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { GlassSurface } from "../glass/GlassSurface";
import { useNativeGlassBacking } from "../glass/glassBacking";
import { MARGIN_BOTTOM, PANEL_RADIUS, PANEL_TOP, RAIL_LEFT } from "./navGeometry";
import { RAIL_COLORS } from "./navSkin";

/**
 * Le panneau de la barre OUVERTE (`.rail::before` de l'artefact) : il arrive de
 * la gauche en paraissant — `opacity` et `translateX` seulement, aucune
 * découpe — sous des icônes qui, elles, ne bougent pas. Monté barre ouverte et
 * le temps de son retour : une vue posée sur la page, même transparente,
 * empêche le moteur de focus de tvOS d'y entrer.
 *
 * Sur Apple TV, le verre du système ; ailleurs, un aplat à la couleur de la
 * marque.
 */

/** Ce dont il glisse en arrivant, en points. */
const SLIDE = 30;

export const NavPanel = memo(function NavPanel({ width, openness }: { width: number; openness: SharedValue<number> }) {
  const backing = useNativeGlassBacking("strong");
  const arrive = useAnimatedStyle(() => ({
    // Le ressort dépasse un peu 1 : l'opacité, jamais.
    opacity: Math.min(1, openness.value * 1.25),
    transform: [{ translateX: -SLIDE * (1 - openness.value) }],
  }));
  return (
    <Animated.View pointerEvents="none" style={[styles.panel, { width }, arrive]}>
      <View style={[StyleSheet.absoluteFill, styles.base, backing]} />
      <GlassSurface radius={PANEL_RADIUS} tone="strong" style={StyleSheet.absoluteFill} />
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  panel: { position: "absolute", left: RAIL_LEFT, top: PANEL_TOP, bottom: MARGIN_BOTTOM },
  base: { borderRadius: PANEL_RADIUS, backgroundColor: RAIL_COLORS.bg1 },
});
