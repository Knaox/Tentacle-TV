import { memo, useMemo } from "react";
import { StyleSheet, Text, View, type StyleProp, type TextStyle, type ViewStyle } from "react-native";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import { fitTitleLines } from "./fitTitle";
import type { TitleCut } from "./titleFit";

/**
 * UN TITRE EN CONDENSÉE sur une ou plusieurs lignes : le plus grand corps qui
 * tient dans `width` sans couper un mot (200 points au plus), les lignes
 * équilibrées et serrées comme sur une affiche.
 *
 * Chaque ligne est un texte à part, dans une boîte à la hauteur de la police
 * qui chevauche sa voisine : un `lineHeight` serré sur un seul texte coupait
 * les accents d'iOS. Aucune mesure à l'écran, un seul rendu.
 */
export interface DisplayTitleProps {
  children: string;
  width: number;
  /** Le plus grand corps : 200 (une scène), 116 (une page), 62 (un volet). */
  max?: number;
  lines?: number;
  /** Tenir `max` : le titre prend une ligne de plus avant de rapetisser (le titre d'une page d'état). */
  steady?: boolean;
  color?: string;
  center?: boolean;
  style?: StyleProp<ViewStyle>;
}

const FACE: Record<TitleCut, TextStyle> = { large: fonts.display, mid: fonts.displayMid, text: fonts.displayText };
/** La hauteur de la police, en corps ; et l'interligne de l'artefact selon le corps. */
const BOX = 1.2;
const leadingOf = (size: number) => (size >= 150 ? 0.86 : size >= 90 ? 0.9 : size >= 50 ? 0.98 : 1.05);

export const DisplayTitle = memo(function DisplayTitle({ children, width, max = 200, lines = 2, steady = false, color, center = false, style }: DisplayTitleProps) {
  const skin = useSkin();
  const fitted = useMemo(() => fitTitleLines(children, max, width, lines, steady), [children, max, width, lines, steady]);
  const box = fitted.size * BOX;
  const line: TextStyle = {
    ...FACE[fitted.cut],
    fontSize: fitted.size,
    lineHeight: box,
    // Dite, sa hauteur n'est pas arrondie au pixel du dessus : les lignes gardent leur pas exact.
    height: fitted.broken ? undefined : box,
    marginVertical: (fitted.size * leadingOf(fitted.size) - box) / 2,
    color: color ?? skin.ink,
    textAlign: center ? "center" : "left",
  };
  return (
    <View pointerEvents="none" accessible accessibilityRole="header" accessibilityLabel={children} style={[{ width }, center && styles.center, style]}>
      {fitted.lines.map((words, i) => (
        <Text key={i} numberOfLines={fitted.broken ? lines : 1} style={line}>{words}</Text>
      ))}
    </View>
  );
});

const styles = StyleSheet.create({ center: { alignSelf: "center" } });
