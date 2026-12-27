/** Octave mobile — la case d'une rangée en sélection : un rond, plein et coché quand elle l'est. */
import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated from "react-native-reanimated";
import { Icon, useSkin } from "@/kit";

export const SelectionCheck = memo(function SelectionCheck({ selected }: { selected: boolean }) {
  const { styles } = useSkin();
  // `key` : le fond d'un style animé donné après coup ne se reprend pas ; la case se remonte.
  return (
    <Animated.View key={String(selected)} style={[st.circle, selected ? styles.fill.key : st.empty, styles.edge[selected ? "key" : "line"]]}>
      {selected ? <Icon name="check-bold" size={13} tone="onKey" /> : null}
    </Animated.View>
  );
});

const st = StyleSheet.create({
  circle: { width: 24, height: 24, borderRadius: 12, borderWidth: 2, alignItems: "center", justifyContent: "center" },
  empty: { backgroundColor: "transparent" },
});
