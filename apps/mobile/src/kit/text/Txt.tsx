import { Children, memo, type ReactNode } from "react";
import type { StyleProp, TextProps, TextStyle } from "react-native";
import Animated from "react-native-reanimated";

import { useSkin, type TextRole } from "../theme";
import { frenchSpaces } from "./frenchSpaces";
import { TYPE, type TextKind } from "./type";

export interface TxtProps extends Omit<TextProps, "style" | "numberOfLines"> {
  /** L'usage du texte (`type.ts`) : « body » d'office. */
  kind?: TextKind;
  /** Son encre : « ink » d'office. */
  tone?: TextRole;
  /** Une encre qui ne suit pas la peau : le blanc posé sur une image ou sur le dégradé. */
  color?: string;
  /** Au plus tant de lignes, puis « … ». */
  lines?: number;
  /** Des chiffres qui changent (une durée, un pourcentage) : de même largeur, rien ne tremble. */
  num?: boolean;
  center?: boolean;
  style?: StyleProp<TextStyle>;
  children?: ReactNode;
}

const NUM: TextStyle = { fontVariant: ["tabular-nums"] };
const CENTER: TextStyle = { textAlign: "center" };

const ON_PICTURE: TextStyle = { textShadowColor: "rgba(10, 7, 16, 0.42)", textShadowRadius: 9, textShadowOffset: { width: 0, height: 0 } };
/** Ce qui se lit à même l'image ; un bouton, une étiquette ont leur fond. */
const LIFTED = new Set<TextKind>(["body", "lead", "strong", "meta", "metaStrong", "note"]);

/** Un texte grandit avec le réglage du système, jusqu'à ce que la mise en page tienne encore. */
const MAX_SCALE = 1.35;

/** Le texte du kit : Figtree, une encre de la peau, la ponctuation à sa place. */
export const Txt = memo(function Txt({ kind = "body", tone = "ink", color, lines, num, center, style, children, ...props }: TxtProps) {
  const { styles, mode, page } = useSkin();
  // En clair, le voile d'une scène est plus léger : une ombre douce tient le texte courant sur ce que l'image a de plus clair.
  const lift = page === "light" && mode === "dark" && LIFTED.has(kind) ? ON_PICTURE : null;
  return (
    // `key` : Reanimated ne reprend pas la couleur d'un style animé donné après coup ; changer d'encre remonte ce texte.
    <Animated.Text
      key={color ?? tone}
      maxFontSizeMultiplier={MAX_SCALE}
      {...props}
      numberOfLines={lines}
      style={[TYPE[kind], num && NUM, center && CENTER, lift, style, color ? { color } : styles.text[tone]]}
    >
      {Children.map(children, (child) => (typeof child === "string" ? frenchSpaces(child) : child))}
    </Animated.Text>
  );
});
