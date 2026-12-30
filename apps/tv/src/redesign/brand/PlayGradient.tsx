import { memo } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import LinearGradient from "react-native-linear-gradient";
import { useSkin } from "../skin/SkinProvider";

/**
 * Le dégradé de la LECTURE : le violet de la marque vers la couleur vive de la
 * peau, assombrie pour porter un texte blanc (`SkinColors.playStops`), à 112°
 * comme au bureau : neuf arrêts calculés en OKLCH, entre lesquels le mélange en
 * RVB de l'appareil ne se voit plus. Remplit son parent.
 */
/** L'angle du CSS (0 vers le haut, sens des aiguilles), calculé sur la boîte : le même dégradé sur un bouton court ou long. */
const ANGLE = 112;
const CENTER = { x: 0.5, y: 0.5 };

export const PlayGradient = memo(function PlayGradient({ style }: { style?: StyleProp<ViewStyle> }) {
  const { playStops } = useSkin();
  return <LinearGradient colors={playStops} useAngle angle={ANGLE} angleCenter={CENTER} style={[StyleSheet.absoluteFill, style]} />;
});
