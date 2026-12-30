import { memo } from "react";
import { StyleSheet, Text } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon, type IconName } from "../../icons/Icon";
import { pressScale, usePressProgress } from "../../motion/pressProgress";
import { focusScale } from "../../render/focusScale";
import { DANGER_INK, FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts } from "../../theme/tokens";

/**
 * La pilule d'une action qui fait sortir du compte — « Changer de serveur »,
 * « Déconnexion », « Se déconnecter » hors ligne.
 *
 * - repos : le remplissage de la peau ; texte plein, ou rosé pour `danger` ;
 * - focus : blanche, comme tout bouton ; `danger` y écrit en rouge
 *   (la convention tvOS d'une action destructive) ;
 * - `armed` (premier appui d'une action à double appui) : le libellé devient
 *   « Confirmer — … », précédé du signe d'alerte.
 */

export interface ConfirmPillProps {
  label: string;
  icon?: IconName;
  tone?: "default" | "danger";
  armed?: boolean;
  /** Le libellé armé (« Confirmer — Déconnexion »). */
  armedLabel?: string;
  focusKey: string;
  onPress?: () => void;
  onFocusChange?: (focused: boolean) => void;
}

const HEIGHT = 76;
const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

export const ConfirmPill = memo(function ConfirmPill(props: ConfirmPillProps) {
  const label = props.armed && props.armedLabel ? props.armedLabel : props.label;
  return (
    <FocusTarget focusKey={props.focusKey} onPress={props.onPress} onFocusChange={props.onFocusChange} accessibilityLabel={label}>
      {(focused) => <Body {...props} label={label} focused={focused} />}
    </FocusTarget>
  );
});

function Body({ label, icon, tone = "default", armed = false, focused }: ConfirmPillProps & { focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  const danger = tone === "danger";
  const color = focused ? (danger ? colors.error : FOCUS_INK) : danger ? DANGER_INK : skin.ink;
  return (
    <Animated.View style={[styles.row, { backgroundColor: focused ? FOCUS_WHITE : skin.fill2 }, lift]}>
      {icon || armed ? <Icon name={armed ? "alert" : icon ?? "alert"} size={33} color={color} /> : null}
      <Text style={[styles.label, { color }]} numberOfLines={1}>{label}</Text>
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  row: { height: HEIGHT, borderRadius: HEIGHT / 2, flexDirection: "row", alignItems: "center", gap: 14, paddingHorizontal: 34 },
  label: { ...fonts.bold, fontSize: 28 },
});
