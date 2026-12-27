import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { Image } from "expo-image";
import Animated from "react-native-reanimated";

import { TITLE_FAMILY } from "../text/type";
import { useSkin, type TextRole } from "../theme";
import { Ring } from "./cards";
import { withOrigin } from "./origin";
import { pictureKey, type PictureSource } from "./Picture";

export interface FaceProps {
  picture?: PictureSource | null;
  /** Le nom de la personne : son initiale prend la place d'une image absente. */
  name: string;
  size?: number;
  /** Une photo d'acteur reste ronde ; une vignette de profil peut être arrondie (`radius`). */
  radius?: number;
  selected?: boolean;
  /** `person:<id>` : sa page part de ce visage. */
  origin?: string;
  style?: StyleProp<ViewStyle>;
}

/** L'initiale d'un nom, à la mesure du visage qu'elle remplace : un grand visage n'a pas une petite lettre. */
export const FaceInitial = memo(function FaceInitial({ name, size, tone }: { name: string; size: number; tone: TextRole }) {
  const { styles } = useSkin();
  const body = Math.max(16, Math.round(size * (size > 60 ? 0.46 : 0.55)));
  return (
    <Animated.Text key={tone} allowFontScaling={false} style={[st.initial, { fontFamily: TITLE_FAMILY[body > 30 ? "large" : "text"], fontSize: body, lineHeight: Math.round(body * 1.24) }, styles.text[tone]]}>
      {[...name.trim()][0]?.toLocaleUpperCase() ?? "?"}
    </Animated.Text>
  );
});

/** Un visage : profil, ami, acteur. Rond d'office. */
export const Face = memo(function Face({ picture, name, size = 40, radius = size / 2, selected, origin, style }: FaceProps) {
  const { styles } = useSkin();
  return (
    <View style={[{ width: size, height: size }, style]} accessible={false}>
      {withOrigin(origin, picture, radius, null, () => (
      <Animated.View style={[st.face, { width: size, height: size, borderRadius: radius }, styles.fill.bg3]}>
        {/* L'initiale est dessous : elle se voit tant que l'image n'est pas là, et si elle ne vient jamais. */}
        <FaceInitial name={name} size={size} tone="ink2" />
        {picture ? <Image source={picture} recyclingKey={pictureKey(picture)} style={StyleSheet.absoluteFill} contentFit="cover" transition={160} accessible={false} /> : null}
      </Animated.View>
      ))}
      {selected ? <Ring radius={radius} /> : null}
    </View>
  );
});

const st = StyleSheet.create({
  face: { alignItems: "center", justifyContent: "center", overflow: "hidden" },
  initial: { includeFontPadding: false },
});
