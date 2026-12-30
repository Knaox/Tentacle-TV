import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { GlassSurface } from "../glass/GlassSurface";
import { RENDER } from "../render/renderProfile";
import { EXPANDED_WIDTH, MARGIN_BOTTOM, PANEL_RADIUS, PANEL_TOP, RAIL_LEFT } from "./navGeometry";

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

export const NavPanel = memo(function NavPanel({ openness }: { openness: SharedValue<number> }) {
  const arrive = useAnimatedStyle(() => {
    // Le ressort dépasse un peu 1 : l'opacité, jamais.
    const opacity = Math.min(1, openness.value * 1.25);
    return RENDER.travel ? { opacity, transform: [{ translateX: -SLIDE * (1 - openness.value) }] } : { opacity };
  });
  return (
    <Animated.View pointerEvents="none" style={[styles.panel, arrive]}>
      <GlassSurface radius={PANEL_RADIUS} tone="regular" style={StyleSheet.absoluteFill} />
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  panel: { position: "absolute", left: RAIL_LEFT, top: PANEL_TOP, bottom: MARGIN_BOTTOM, width: EXPANDED_WIDTH },
});
