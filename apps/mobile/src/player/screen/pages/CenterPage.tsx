import type { ReactNode } from "react";
import { ScrollView, StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import type { PlayerLayout } from "../screenTokens";

/** Une page du lecteur, au milieu de l'écran : la fin, une question. Trop haute (téléphone couché, grand texte), elle défile. */
export function CenterPage({ layout, children, style, through }: {
  layout: PlayerLayout;
  children: ReactNode;
  style?: StyleProp<ViewStyle>;
  /** Ce qui l'entoure reste au doigt : la page répond sous elle. */
  through?: boolean;
}) {
  return (
    <ScrollView
      pointerEvents={through ? "box-none" : "auto"} style={StyleSheet.absoluteFill} showsVerticalScrollIndicator={false} bounces={false}
      contentContainerStyle={[st.page, { paddingTop: layout.top + 20, paddingBottom: layout.bottom + 20 }]}
    >
      <View style={[st.column, style]}>{children}</View>
    </ScrollView>
  );
}

const st = StyleSheet.create({
  page: { flexGrow: 1, justifyContent: "center", alignItems: "center", paddingHorizontal: 24 },
  column: { width: "100%", maxWidth: 620, alignItems: "center" },
});
