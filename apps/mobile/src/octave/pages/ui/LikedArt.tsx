/** Le violet et le rose d'Octave, et son cœur : l'image des titres likés, sur leur page comme dans la bibliothèque. */
import type { ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { ActionGradient, Icon } from "@/kit";

export function LikedArt({ icon, style, children }: { icon?: number; style?: StyleProp<ViewStyle>; children?: ReactNode }) {
  return (
    <View style={[st.art, style]}>
      <ActionGradient />
      {icon ? <Icon name="heart-fill" size={icon} color="#ffffff" /> : null}
      {children}
    </View>
  );
}

const st = StyleSheet.create({ art: { overflow: "hidden", alignItems: "center", justifyContent: "center", borderCurve: "continuous" } });
