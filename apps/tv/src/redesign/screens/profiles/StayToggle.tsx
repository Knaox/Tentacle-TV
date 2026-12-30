import { memo } from "react";
import { StyleSheet, Text } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { CheckMark } from "../../controls/CheckMark";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { pressScale, usePressProgress } from "../../motion/pressProgress";
import { focusScale } from "../../render/focusScale";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";

/**
 * « Ne plus proposer à l'ouverture » : une case sous les portraits, dans la
 * pilule de toute cible — remplissage de la peau au repos, blanche au focus.
 */
const HEIGHT = 60;
const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

export const StayToggle = memo(function StayToggle({ label, checked, focusKey, accessibilityLabel, disabled, onPress }: {
  label: string;
  checked: boolean;
  focusKey: string;
  accessibilityLabel: string;
  disabled?: boolean;
  onPress?: () => void;
}) {
  return (
    <FocusTarget focusKey={focusKey} onPress={onPress} accessibilityLabel={accessibilityLabel} disabled={disabled}>
      {(focused) => <Body label={label} checked={checked} focused={focused} />}
    </FocusTarget>
  );
});

function Body({ label, checked, focused }: { label: string; checked: boolean; focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  return (
    <Animated.View style={[styles.row, { backgroundColor: focused ? FOCUS_WHITE : skin.fill2 }, lift]}>
      <CheckMark checked={checked} focused={focused} size={32} />
      <Text style={[styles.label, { color: focused ? FOCUS_INK : skin.ink }]} numberOfLines={1}>{label}</Text>
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  row: { height: HEIGHT, borderRadius: HEIGHT / 2, flexDirection: "row", alignItems: "center", gap: 14, paddingLeft: 16, paddingRight: 26 },
  label: { ...fonts.bold, fontSize: 25 },
});
