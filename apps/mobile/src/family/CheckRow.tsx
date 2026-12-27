import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { Icon, Press, Txt, useSkin } from "@/kit";
import { haptic } from "@/utils/haptics";

interface CheckRowProps {
  label: string;
  hint?: string;
  checked: boolean;
  onToggle: () => void;
  testID?: string;
  lines?: number;
  style?: StyleProp<ViewStyle>;
}

/** Une phrase à cocher : sa case se voit vide, on sait qu'elle attend. */
export const CheckRow = memo(function CheckRow({ label, hint, checked, onToggle, testID, lines, style }: CheckRowProps) {
  const { styles } = useSkin();
  return (
    <Press
      testID={testID} role="checkbox" label={label} hint={hint} state={{ checked }} scale={0.98}
      onPress={() => { haptic("select"); onToggle(); }} style={[st.row, style]}
    >
      <View style={st.box}>
        <Animated.View style={[StyleSheet.absoluteFill, st.round, checked ? styles.fill.key : styles.fill.fill2]} />
        {checked ? <Icon name="check-bold" size={14} tone="onKey" /> : null}
      </View>
      <Txt kind="button" lines={lines} style={st.words}>{label}</Txt>
    </Press>
  );
});

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 12, minHeight: 44 },
  box: { width: 24, height: 24, alignItems: "center", justifyContent: "center" },
  round: { borderRadius: 8 },
  words: { flexShrink: 1 },
});
