import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn } from "react-native-reanimated";
import { MOTION_ENABLED } from "../../motion/motion";
import { FOCUS_SCALES } from "../../render/focusScale";

/**
 * L'arrivée d'une page ou d'une étape. Apple TV : rien ici, ce sont ses morceaux
 * qui montent (`Rise`) — un fondu plein cadre y coûterait une passe hors écran
 * de la taille de l'écran. Android TV : un fondu bref, et rien d'autre.
 */
const FADE_MS = 160;

export function PageArrival({ children }: { children: ReactNode }) {
  if (FOCUS_SCALES || !MOTION_ENABLED) return <View style={styles.fill}>{children}</View>;
  return <Animated.View entering={FadeIn.duration(FADE_MS)} style={styles.fill}>{children}</Animated.View>;
}

const styles = StyleSheet.create({ fill: { flex: 1 } });
