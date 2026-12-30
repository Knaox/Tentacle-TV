import { memo } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import LinearGradient from "react-native-linear-gradient";
import { useSkin } from "../skin/SkinProvider";

/**
 * Le dégradé de la LECTURE : le violet de la marque vers la couleur vive de la
 * peau, assombrie pour porter un texte blanc (`SkinColors.play`), à 112° comme
 * au bureau. Trois arrêts : celui du milieu est calculé en OKLCH, un mélange en
 * RVB passerait par un gris. Remplit son parent.
 */
const START = { x: 0, y: 0.2 };
const END = { x: 1, y: 0.8 };
const STOPS = [0, 0.5, 1];

export const PlayGradient = memo(function PlayGradient({ style }: { style?: StyleProp<ViewStyle> }) {
  const { play, playMiddle } = useSkin();
  return <LinearGradient colors={[play[0], playMiddle, play[1]]} locations={STOPS} start={START} end={END} style={[StyleSheet.absoluteFill, style]} />;
});
