/** Le repère d'une affiche qu'on peut choisir : un rond vide, ou sa coche. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { Icon, Ring, useSkin } from "@/kit";

export const SelectMark = memo(function SelectMark({ on, radius = 12 }: { on: boolean; radius?: number }) {
  const { styles } = useSkin();
  return (
    <View pointerEvents="none" style={StyleSheet.absoluteFill}>
      {/* Pas choisie : un voile de la couleur d'une scène, jamais blanc. */}
      {on ? <Ring radius={radius} /> : <View style={[StyleSheet.absoluteFill, st.veil, { borderRadius: radius }]} />}
      <Animated.View key={String(on)} style={[st.mark, on ? styles.fill.key : styles.fill.badge]}>
        {on ? <Icon name="check-bold" size={14} tone="onKey" /> : <View style={st.empty} />}
      </Animated.View>
    </View>
  );
});

const st = StyleSheet.create({
  veil: { backgroundColor: "rgba(16, 12, 22, 0.28)" },
  mark: { position: "absolute", left: 7, top: 7, width: 26, height: 26, borderRadius: 13, alignItems: "center", justifyContent: "center" },
  empty: { width: 18, height: 18, borderRadius: 9, borderWidth: 1.5, borderColor: "rgba(255, 255, 255, 0.9)" },
});
