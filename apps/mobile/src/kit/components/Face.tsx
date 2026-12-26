import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { Image } from "expo-image";
import Animated from "react-native-reanimated";

import { Title } from "../text/Title";
import { useSkin } from "../theme";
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

/** Un visage : profil, ami, acteur. Rond d'office. */
export const Face = memo(function Face({ picture, name, size = 40, radius = size / 2, selected, origin, style }: FaceProps) {
  const { styles } = useSkin();
  return (
    <View style={[{ width: size, height: size }, style]} accessible={false}>
      {withOrigin(origin, pictureKey(picture), radius, (
      <Animated.View style={[st.face, { width: size, height: size, borderRadius: radius }, styles.fill.bg3]}>
        {/* L'initiale est dessous : elle se voit tant que l'image n'est pas là, et si elle ne vient jamais. */}
        <Title size="item" tone="ink2">{[...name.trim()][0]?.toLocaleUpperCase() ?? "?"}</Title>
        {picture ? <Image source={picture} recyclingKey={pictureKey(picture)} style={StyleSheet.absoluteFill} contentFit="cover" transition={160} accessible={false} /> : null}
      </Animated.View>
      ))}
      {selected ? <Ring radius={radius} /> : null}
    </View>
  );
});

const st = StyleSheet.create({
  face: { alignItems: "center", justifyContent: "center", overflow: "hidden" },
});
