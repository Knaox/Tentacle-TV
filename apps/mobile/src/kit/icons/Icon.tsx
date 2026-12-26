import { memo } from "react";
import type { StyleProp, TextStyle } from "react-native";
import Animated from "react-native-reanimated";

import { useSkin, type TextRole } from "../theme";
import { GLYPHS } from "./glyphs.generated";

export type IconName = keyof typeof GLYPHS;

export interface IconProps {
  /** Le nom Phosphor et sa graisse, comme dans la maquette : `play-fill`, `heart-regular`, `check-bold`. */
  name: IconName;
  size?: number;
  /** Une encre de la peau ; ou `color`, pour une couleur qui n'en dépend pas (l'étoile, le blanc sur une image). */
  tone?: TextRole;
  color?: string;
  style?: StyleProp<TextStyle>;
}

/**
 * Une icône est une LETTRE (`TentacleIcons.ttf`) : une seule vue, une couleur qui suit la peau comme un texte. Elle ne
 * dit rien à VoiceOver : c'est le bouton qui la porte qui se nomme.
 */
export const Icon = memo(function Icon({ name, size = 20, tone = "ink", color, style }: IconProps) {
  const { styles } = useSkin();
  return (
    <Animated.Text
      key={color ?? tone}
      allowFontScaling={false}
      accessible={false}
      importantForAccessibility="no-hide-descendants"
      accessibilityElementsHidden
      style={[
        { fontFamily: "TentacleIcons", fontSize: size, lineHeight: size, width: size, height: size, includeFontPadding: false, textAlign: "center" },
        style,
        color ? { color } : styles.text[tone],
      ]}
    >
      {String.fromCharCode(GLYPHS[name])}
    </Animated.Text>
  );
});
