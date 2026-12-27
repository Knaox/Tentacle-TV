/** Ce qu'une pochette dit au coin : « En partie », « Importé », « Pas lisible ». Une icône ET un mot : jamais la seule couleur. */
import { StyleSheet, View } from "react-native";
import { Icon, Txt, type IconName } from "@/kit";

export function CoverTag({ icon, label, children }: { icon: IconName; label?: string; children?: string }) {
  return (
    <View pointerEvents="none" accessible={!!label} accessibilityLabel={label} style={st.tag}>
      <Icon name={icon} size={12} color="#ffffff" />
      {children ? <Txt kind="tag" color="#ffffff" lines={1} maxFontSizeMultiplier={1.1}>{children}</Txt> : null}
    </View>
  );
}

const st = StyleSheet.create({
  tag: { position: "absolute", left: 8, top: 8, maxWidth: "88%", flexDirection: "row", alignItems: "center", gap: 5, height: 24, paddingHorizontal: 8, borderRadius: 12, backgroundColor: "rgba(16, 12, 20, 0.72)" },
});
