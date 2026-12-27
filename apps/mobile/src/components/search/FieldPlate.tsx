/** Sur un aplat, le verre du champ de recherche ne se voit pas : il se pose sur une plaque. Claire et un peu levée sur la page, de la couleur des autres réglages dans une feuille. */
import type { ReactNode } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { useSkin } from "@/kit";

export function FieldPlate({ sheet, style, children }: { sheet?: boolean; style?: StyleProp<ViewStyle>; children: ReactNode }) {
  const { styles } = useSkin();
  return <Animated.View style={[st.plate, sheet ? null : st.raised, style, sheet ? styles.fill.fill : styles.fill.glassSolid]}>{children}</Animated.View>;
}

const st = StyleSheet.create({
  plate: { borderRadius: 28, borderCurve: "continuous" },
  raised: { boxShadow: "0px 8px 24px 0px rgba(20, 12, 36, 0.10)" },
});
