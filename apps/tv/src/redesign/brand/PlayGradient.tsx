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
/** L'angle du CSS (0 vers le haut, sens des aiguilles), calculé sur la boîte : le même dégradé sur un bouton court ou long. */
const ANGLE = 112;
const CENTER = { x: 0.5, y: 0.5 };
const STOPS = [0, 0.5, 1];

export const PlayGradient = memo(function PlayGradient({ style }: { style?: StyleProp<ViewStyle> }) {
  const { play, playMiddle } = useSkin();
  return <LinearGradient colors={[play[0], playMiddle, play[1]]} locations={STOPS} useAngle angle={ANGLE} angleCenter={CENTER} style={[StyleSheet.absoluteFill, style]} />;
});
