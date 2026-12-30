import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FocusTarget } from "../focus/FocusTarget";
import { useFocusProgress } from "../focus/useFocusProgress";
import { Icon, type IconName } from "../icons/Icon";
import { pressScale, usePressProgress } from "../motion/pressProgress";
import { focusScale } from "../render/focusScale";
import { FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../skin/skin";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";

/**
 * La pastille : filtres, genres, saisons, choix d'un réglage.
 *
 * - repos : le remplissage léger de la peau ;
 * - `selected` : le voile de la couleur vive, texte plein — ce qui est retenu ;
 * - focus : un aplat blanc, texte sombre ;
 * - `absent` : ce qui n'est PAS là (une saison à demander, au bout des onglets
 *   de la fiche) — aucun fond, un tireté, le texte en retrait.
 * `detail` : une valeur à droite (« 3 », « 2019–2024 »). `trailingIcon` :
 * la croix d'un filtre actif, le chevron d'une liste. `leading` : un signe
 * dessiné à la place de l'icône (le camembert d'une saison demandée).
 */

export interface ChipProps {
  label: string;
  detail?: string;
  icon?: IconName;
  /** Rendu à la place de `icon`, au repos comme au focus. */
  leading?: ReactNode;
  trailingIcon?: IconName;
  selected?: boolean;
  absent?: boolean;
  size?: "lg" | "md";
  focusKey?: string;
  /** Ce que dit un lecteur d'écran, quand le libellé n'y suffit pas (son état). */
  accessibilityLabel?: string;
  onPress?: () => void;
  onFocusChange?: (focused: boolean) => void;
}

const SIZES = {
  lg: { height: 60, padX: 26, text: 25, icon: 30 },
  md: { height: 52, padX: 22, text: 24, icon: 27 },
} as const;
const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

export const Chip = memo(function Chip(props: ChipProps) {
  return (
    <FocusTarget focusKey={props.focusKey} onPress={props.onPress} onFocusChange={props.onFocusChange} accessibilityLabel={props.accessibilityLabel ?? props.label}>
      {(focused) => <ChipBody {...props} focused={focused} />}
    </FocusTarget>
  );
});

function ChipBody({ label, detail, icon, leading, trailingIcon, selected = false, absent = false, size = "lg", focused }: ChipProps & { focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  const s = SIZES[size];
  const color = focused ? FOCUS_INK : absent ? skin.ink3 : selected ? skin.ink : skin.ink2;
  const soft = focused ? FOCUS_INK_SOFT : skin.ink3;
  const ground = focused ? FOCUS_WHITE : absent ? undefined : selected ? skin.soft : skin.fill;
  return (
    <Animated.View style={[styles.row, { height: s.height, paddingHorizontal: s.padX, borderRadius: s.height / 2, backgroundColor: ground }, lift]}>
      {absent && !focused ? (
        <View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.absentRing, { borderRadius: s.height / 2, borderColor: skin.line }]} />
      ) : null}
      {leading ?? (icon ? <Icon name={icon} size={s.icon} color={color} /> : null)}
      <Text style={[styles.label, { fontSize: s.text, color }]} numberOfLines={1}>{label}</Text>
      {detail ? <Text style={[styles.detail, { fontSize: s.text, color: soft }]} numberOfLines={1}>{detail}</Text> : null}
      {trailingIcon ? <Icon name={trailingIcon} size={22} color={color} /> : null}
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 12 },
  absentRing: { borderWidth: 2, borderStyle: "dashed" },
  label: { ...fonts.semibold },
  detail: { ...fonts.medium },
});
