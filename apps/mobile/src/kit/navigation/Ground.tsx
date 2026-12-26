/**
 * Le fond d'un écran pendant que son image grandit, en thème clair : la couleur d'une scène, jamais celle de la page.
 * L'affiche sombre qui pâlit sur une feuille blanche, puis une scène sombre qui arrive : c'était un éclair. Il s'efface une
 * fois l'écran posé, sous une page qui a son contenu.
 */
import { StyleSheet } from "react-native";
import Animated, { useAnimatedReaction, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { useTheme } from "@/theme";
import { fadeTo } from "../motion";
import { INK } from "../theme/inkFace";
import type { MotionEntry } from "./motionEntry";

const STAGE = INK.light?.stage ?? INK.dark.stage;

export function Ground({ entry }: { entry: MotionEntry }) {
  const light = useTheme().scheme === "light";
  if (!light || entry.image === null || entry.opened) return null;
  return <Stage entry={entry} />;
}

function Stage({ entry: { settled } }: { entry: MotionEntry }) {
  const shown = useSharedValue(1);
  useAnimatedReaction(() => settled.value === 1, (posed, before) => {
    if (posed && !before && shown.value === 1) shown.value = fadeTo(0, 240);
  }, [settled]);
  const style = useAnimatedStyle(() => ({ opacity: shown.value }));
  return <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, { backgroundColor: STAGE }, style]} />;
}
