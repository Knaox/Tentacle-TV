import { memo, useMemo } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import { Image } from "expo-image";
import Animated from "react-native-reanimated";

import { useSkin } from "../theme";
import { ribbonUri } from "./ribbonImage";

export interface ColorRibbonProps {
  /** Les couleurs du film, du premier plan au générique (`#rrggbb`), telles que le moteur les rend. */
  colors: readonly string[];
  height?: number;
  radius?: number;
  /** Debout : le spectre d'une bibliothèque, au bord droit du téléphone. */
  vertical?: boolean;
  /** Ce qu'il montre, pour VoiceOver. */
  label?: string;
  style?: StyleProp<ViewStyle>;
}

/** Le film en couleurs. UNE image d'un point de haut, étirée : deux cents couleurs ne coûtent qu'une vue. */
export const ColorRibbon = memo(function ColorRibbon({ colors, height = 10, radius, vertical, label, style }: ColorRibbonProps) {
  const { styles } = useSkin();
  const uri = useMemo(() => ribbonUri(colors, vertical), [colors, vertical]);
  const size: ViewStyle = vertical ? { width: height, alignSelf: "stretch" } : { height, alignSelf: "stretch" };
  return (
    <Animated.View
      accessible={!!label} accessibilityRole={label ? "image" : undefined} accessibilityLabel={label}
      style={[st.ribbon, size, { borderRadius: radius ?? height / 2 }, style, styles.fill.fill2]}
    >
      {uri ? <Image source={uri} style={StyleSheet.absoluteFill} contentFit="fill" accessible={false} /> : null}
    </Animated.View>
  );
});

const st = StyleSheet.create({ ribbon: { overflow: "hidden" } });
