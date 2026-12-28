import { memo, useMemo } from "react";
import { StyleSheet, View, type StyleProp, type TextStyle, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";

import { useContentWidth, useKitSize, useSkin, type TextRole } from "../theme";
import { frenchSpaces } from "./frenchSpaces";
import { fitTitle, type TitleCut } from "./titleFit";
import { titleLetters } from "./titleLetters";
import { TITLE_FAMILY } from "./type";

interface TitleBase {
  children: string;
  tone?: TextRole;
  center?: boolean;
  style?: StyleProp<ViewStyle>;
}

interface GiantTitleProps extends TitleBase {
  /**
   * `film` : le titre d'une scène, d'une fiche. `page` : celui d'une page (« Ma liste »). Chacun prend la plus grande
   * taille qui tient, sans couper un mot. `caption` : un nom dans un petit cadre (une affiche absente).
   */
  size: "film" | "page" | "caption";
  /** Le plus grand corps, à l'échelle de la maquette (un écran de 393 points) : 104 pour un film, 66 pour une page. */
  max?: number;
  lines?: number;
  /** La largeur offerte ; absente : celle entre les marges de la page. */
  width?: number;
}

/** L'interligne d'un titre géant, et la boîte où chaque ligne se dessine : assez haute pour ses accents. */
const GIANT = { film: { max: 104, min: 46, floor: 20, leading: 0.87 }, page: { max: 66, min: 34, floor: 18, leading: 0.92 }, caption: { max: 22, min: 13, floor: 10, leading: 1.04 } } as const;
const BOX = 1.24;

/**
 * Un titre géant, en condensée. Chaque ligne est un texte à part dans une boîte plus haute que l'interligne, qui
 * chevauche sa voisine : un « É » ne se coupe jamais, et les lignes restent serrées comme sur une affiche.
 */
export const GiantTitle = memo(function GiantTitle({ children, size, max, lines = 2, width, tone = "ink", center, style }: GiantTitleProps) {
  const { styles } = useSkin();
  const { unit } = useKitSize();
  const content = useContentWidth();
  const spec = GIANT[size];
  const room = Math.min(width ?? content, content);
  const fitted = useMemo(
    () => fitTitle(children, { width: room, max: (max ?? spec.max) * unit, min: spec.min * unit, floor: spec.floor * unit, lines }),
    [children, room, max, spec, unit, lines],
  );
  if (fitted.broken) {
    return (
      <Animated.Text
        key={tone} accessibilityRole="header" allowFontScaling={false} numberOfLines={4}
        style={[{ fontFamily: TITLE_FAMILY[fitted.cut], fontSize: fitted.size, lineHeight: Math.round(fitted.size * 1.14), textAlign: center ? "center" : "left" }, style as StyleProp<TextStyle>, styles.text[tone]]}
      >
        {titleLetters(children)}
      </Animated.Text>
    );
  }
  const box = Math.round(fitted.size * BOX);
  const overlap = (fitted.size * spec.leading - box) / 2;
  const text: TextStyle = {
    fontFamily: TITLE_FAMILY[fitted.cut], fontSize: fitted.size, lineHeight: box, height: box, marginVertical: overlap,
    textAlign: center ? "center" : "left", includeFontPadding: false,
  };
  return (
    // Sa boîte dépasse ses lettres : elle laisse passer le doigt vers ce qu'elle frôle, ou vers l'image d'une scène.
    <View pointerEvents="none" accessible accessibilityRole="header" accessibilityLabel={children} style={style}>
      {fitted.lines.map((line, i) => (
        <Animated.Text key={`${tone}${i}`} allowFontScaling={false} numberOfLines={1} style={[text, styles.text[tone]]}>
          {line}
        </Animated.Text>
      ))}
    </View>
  );
});

interface SmallTitleProps extends TitleBase {
  /** `card` : une feuille, une carte (34). `section` : une rangée (25, 28 sur tablette). `item` : une tuile, la rangée de reprise (22). Une ligne de liste prend `section`. */
  size: "card" | "section" | "item";
  lines?: number;
}

const SMALL = { card: { size: 34, cut: "text" }, section: { size: 25, cut: "text" }, item: { size: 22, cut: "text" } } as const satisfies Record<string, { size: number; cut: TitleCut }>;

/** Les titres courants : même condensée, taille fixe, repliés comme un texte. */
export const Title = memo(function Title({ children, size, tone = "ink", center, lines, style }: SmallTitleProps) {
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const spec = SMALL[size];
  const fontSize = size === "section" && pad ? 28 : spec.size;
  // La boîte garde la place des accents ; la marge rend l'interligne serré de la maquette.
  const lineHeight = Math.round(fontSize * 1.14);
  const trim = -Math.round(fontSize * 0.05);
  return (
    <Animated.Text
      key={tone}
      accessibilityRole="header"
      accessibilityLabel={children}
      maxFontSizeMultiplier={1.2}
      numberOfLines={lines}
      style={[
        { fontFamily: TITLE_FAMILY[spec.cut], fontSize, lineHeight, marginVertical: trim },
        st.small, center && st.center, style as StyleProp<TextStyle>, styles.text[tone],
      ]}
    >
      {frenchSpaces(titleLetters(children))}
    </Animated.Text>
  );
});

const st = StyleSheet.create({
  small: { includeFontPadding: false },
  center: { textAlign: "center" },
});
