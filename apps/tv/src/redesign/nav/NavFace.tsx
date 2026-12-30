import type { ReactNode } from "react";
import { StyleSheet, Text, View, type StyleProp, type TextStyle, type ViewStyle } from "react-native";
import LinearGradient from "react-native-linear-gradient";
import Animated, { runOnJS, useAnimatedReaction, useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { Icon, type IconName } from "../icons/Icon";
import { FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../skin/skin";
import { ICON, ICON_PAD, ITEM, LABEL_LEFT } from "./navGeometry";
import { ACTIVE_END, ACTIVE_GRADIENT, ACTIVE_START, RAIL_COLORS } from "./navSkin";
import { navText } from "./navText";

/**
 * Le DESSIN d'une entrée de la barre, sans focus ni geste : le pictogramme, le
 * libellé à côté, ce qu'il y a derrière à droite (« +3 »). Trois encres :
 * `rest`, `active` (la page courante, sur le dégradé de la marque, son
 * pictogramme plein), `focus` (noir sur le blanc du focus). Partagé par les
 * entrées (`NavItem`), le compte (`NavAccountItem`) et la barre montrée à la
 * préconfiguration (`screens/railSetup/RailPreview`).
 */

export type NavInk = "rest" | "active" | "focus";

const INK: Readonly<Record<NavInk, string>> = {
  rest: RAIL_COLORS.ink2,
  active: "#ffffff",
  focus: FOCUS_INK,
};

export const navInkSoft = (ink: NavInk): string => (ink === "focus" ? FOCUS_INK_SOFT : RAIL_COLORS.ink3);
export const navInk = (ink: NavInk): string => INK[ink];

export interface NavFaceProps {
  icon: IconName;
  label: string;
  /** À droite du libellé, barre ouverte. */
  badge?: string | null;
  ink: NavInk;
  /** Le pictogramme plein : l'entrée de la page courante, même sous le focus. */
  filled?: boolean;
  width: number;
  /** Les libellés sont dessinés, dans une colonne de cette largeur. */
  labels: boolean;
  labelWidth: number;
  labelStyle?: StyleProp<ViewStyle>;
}

export function NavFace({ icon, label, badge, ink, filled = false, width, labels, labelWidth, labelStyle }: NavFaceProps) {
  const color = INK[ink];
  return (
    <View style={[styles.row, { width }]}>
      <Icon name={icon} size={ICON} color={color} filled={filled} />
      {labels ? (
        <Animated.View style={[styles.texts, { width: labelWidth }, labelStyle]}>
          <Text style={[navText.label, styles.label, { color }]} numberOfLines={1}>
            {label}
          </Text>
          {badge ? <NavBadge label={badge} ink={ink} /> : null}
        </Animated.View>
      ) : null}
    </View>
  );
}

/** La pastille d'une entrée : ce qui l'attend derrière. */
export function NavBadge({ label, ink, style }: { label: string; ink: NavInk; style?: StyleProp<TextStyle> }) {
  return (
    <View style={[styles.badge, ink === "focus" && styles.badgeOnFocus]}>
      <Text style={[navText.badge, { color: INK[ink] }, style]} numberOfLines={1}>{label}</Text>
    </View>
  );
}

/** L'entrée de la page courante : le dégradé de la marque, à demi-force. */
export function ActiveFill({ radius }: { radius: number }) {
  return <LinearGradient colors={ACTIVE_GRADIENT} start={ACTIVE_START} end={ACTIVE_END} style={[StyleSheet.absoluteFill, { borderRadius: radius }]} />;
}

/** Le blanc du focus, en fondu ; il dit quand il s'est éteint, focus parti
 *  (`useFocusDressing` le démonte alors). */
export function FocusFill({ progress, focused, radius, onSettled, children }: {
  progress: SharedValue<number>;
  focused: boolean;
  radius: number;
  onSettled: () => void;
  children: ReactNode;
}) {
  const whiteLayer = useAnimatedStyle(() => ({ opacity: progress.value }));
  useAnimatedReaction(
    () => progress.value < 0.002,
    (rested, previous) => {
      if (!focused && rested && previous !== true) runOnJS(onSettled)();
    },
    [focused, onSettled],
  );
  return <Animated.View style={[StyleSheet.absoluteFill, styles.focusFill, { borderRadius: radius }, whiteLayer]}>{children}</Animated.View>;
}

const styles = StyleSheet.create({
  row: { height: ITEM, flexDirection: "row", alignItems: "center", paddingLeft: ICON_PAD },
  // Posés à côté du pictogramme, à la largeur de la barre ouverte : au repli, ils
  // s'effacent pendant que l'entrée a déjà repris sa taille de pictogramme.
  texts: { position: "absolute", left: LABEL_LEFT, top: 0, bottom: 0, flexDirection: "row", alignItems: "center", gap: 12 },
  label: { flex: 1 },
  badge: { borderRadius: 16, paddingHorizontal: 12, paddingVertical: 3, backgroundColor: RAIL_COLORS.fill2 },
  badgeOnFocus: { backgroundColor: "rgba(20, 16, 24, 0.12)" },
  focusFill: { backgroundColor: FOCUS_WHITE },
});
