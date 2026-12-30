import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { CheckMark } from "../../controls/CheckMark";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon, type IconName } from "../../icons/Icon";
import { pressScale, usePressProgress } from "../../motion/pressProgress";
import { focusScale } from "../../render/focusScale";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";

/**
 * Un bouton posé SUR un portrait plein cadre (« Gérer les profils », en haut à
 * gauche de « Qui regarde ? ») : la pilule de toujours, sur un fond sombre qui
 * tient sur n'importe quelle image. `checked` : une case, à la place du signe.
 * `veiled` : focalisable à sa place, mais rien ne s'en dessine.
 */
const HEIGHT = 76;
const GROUND = "rgba(20, 10, 34, 0.72)";
const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

export const OverlayPill = memo(function OverlayPill({ label, icon, checked, veiled = false, focusKey, accessibilityLabel, disabled, onPress, onFocusChange }: {
  label: string;
  icon?: IconName;
  checked?: boolean;
  veiled?: boolean;
  focusKey: string;
  accessibilityLabel?: string;
  disabled?: boolean;
  onPress?: () => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  return (
    <FocusTarget focusKey={focusKey} onPress={onPress} onFocusChange={onFocusChange} accessibilityLabel={accessibilityLabel ?? label} disabled={disabled}>
      {(focused) => <Body label={label} icon={icon} checked={checked} focused={focused} hidden={veiled && !focused} />}
    </FocusTarget>
  );
});

function Body({ label, icon, checked, focused, hidden }: { label: string; icon?: IconName; checked?: boolean; focused: boolean; hidden: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  const color = focused ? FOCUS_INK : skin.ink;
  return (
    <Animated.View style={[styles.pill, { backgroundColor: hidden ? undefined : focused ? FOCUS_WHITE : GROUND }, lift]}>
      <View style={[styles.content, hidden ? styles.hidden : null]}>
        {checked !== undefined ? <CheckMark checked={checked} focused={focused} size={36} /> : icon ? <Icon name={icon} size={33.6} color={color} /> : null}
        <Text style={[styles.label, { color }]} numberOfLines={1}>{label}</Text>
      </View>
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  pill: { height: HEIGHT, borderRadius: HEIGHT / 2, borderCurve: "circular", paddingHorizontal: 34, justifyContent: "center" },
  content: { flexDirection: "row", alignItems: "center", gap: 14 },
  hidden: { opacity: 0 },
  label: { ...fonts.bold, fontSize: 28 },
});
