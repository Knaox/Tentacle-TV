import { memo, useEffect } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue } from "react-native-reanimated";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon } from "../../icons/Icon";
import { motionTo } from "../../motion/motion";
import { focusScale } from "../../render/focusScale";
import { DANGER_INK, FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts } from "../../theme/tokens";

/**
 * Un cran de l'échelle horizontale (`RatingRuler`, artefact « Mue TV »,
 * `.rk`) : sa valeur, « 7 ». Le cran visé est au CENTRE ; les autres
 * pâlissent avec la distance, comme sur une molette. Au focus, un rond BLANC
 * à l'encre sombre. La note posée porte un point dans la couleur vive.
 * `remove` : « Retirer la note », au bout, en rouge ; sans note posée
 * (retirée depuis l'ouverture), il reste à sa place, éteint.
 */

export const RULER_CELL = { width: 84, height: 84, gap: 10, removeWidth: 260 } as const;

const LIFT = focusScale(1.06) - 1;
const DIM_MS = 200;

/** L'opacité d'un cran selon sa distance au centre ; au-delà de quatre crans,
 *  il s'efface : la règle ne montre jamais un cran coupé par son bord. */
function fadeOf(distance: number): number {
  return [1, 0.78, 0.56, 0.36, 0.18][distance] ?? 0;
}

export const RulerCell = memo(function RulerCell({
  score,
  label,
  distance,
  current = false,
  disabled = false,
  focusKey,
  onPress,
  onFocusChange,
}: {
  /** La valeur du cran, 1 à 10 ; `null` : « Retirer la note ». */
  score: number | null;
  /** Le libellé dit (« Noter 7 sur 10 », « Retirer la note »). */
  label: string;
  /** Le nombre de crans jusqu'au centre. */
  distance: number;
  /** Ce cran est la note posée. */
  current?: boolean;
  /** L'échelle attend sa note, ou le retrait n'a plus rien à retirer. */
  disabled?: boolean;
  focusKey: string;
  onPress?: () => void;
  onFocusChange: (focused: boolean) => void;
}) {
  return (
    <FocusTarget
      focusKey={focusKey}
      onPress={onPress}
      onFocusChange={onFocusChange}
      disabled={disabled && score !== null}
      accessibilityLabel={label}
    >
      {(focused) => <Cell score={score} label={label} distance={distance} current={current} off={disabled} focused={focused} />}
    </FocusTarget>
  );
});

function Cell({ score, label, distance, current, off, focused }: {
  score: number | null;
  label: string;
  distance: number;
  current: boolean;
  off: boolean;
  focused: boolean;
}) {
  const skin = useSkin();
  const reduced = useReducedMotion();
  const p = useFocusProgress(focused);
  const fade = useSharedValue(fadeOf(distance));
  useEffect(() => {
    fade.value = motionTo(fadeOf(distance), DIM_MS, reduced);
  }, [distance, reduced, fade]);
  // Le pâlissement (la distance au centre : tous les crans à chaque pas) et
  // l'agrandissement (le focus) en deux styles : un cran qui pâlit ne renvoie
  // plus sa transformation à chaque image (Reanimated renvoie un style entier
  // dès qu'une valeur change — `CardFrame`).
  const dim = useAnimatedStyle(() => ({ opacity: fade.value }));
  const grow = useAnimatedStyle(() => ({ transform: [{ scale: 1 + LIFT * p.value }] }));
  const remove = score === null;
  const danger = focused ? colors.error : DANGER_INK;
  return (
    <Animated.View
      style={[styles.cell, remove && styles.remove, { backgroundColor: focused ? FOCUS_WHITE : remove ? skin.fill : "transparent" }, off && styles.off, dim, grow]}
    >
      {remove ? (
        <>
          <Icon name="xCircle" size={28} color={danger} />
          <Text style={[styles.removeLabel, { color: danger }]} numberOfLines={1}>{label}</Text>
        </>
      ) : (
        <>
          <Text style={[styles.value, { color: focused ? FOCUS_INK : current ? skin.key : skin.ink2 }]}>{score}</Text>
          {current ? <View style={[styles.dot, { backgroundColor: focused ? FOCUS_INK : skin.key }]} /> : null}
        </>
      )}
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  cell: {
    width: RULER_CELL.width,
    height: RULER_CELL.height,
    alignItems: "center",
    justifyContent: "center",
    borderRadius: RULER_CELL.height / 2,
  },
  remove: { width: RULER_CELL.removeWidth, flexDirection: "row", gap: 12, paddingHorizontal: 24 },
  off: { opacity: 0.4 },
  value: { ...fonts.extrabold, fontSize: 34, lineHeight: 42, fontVariant: ["tabular-nums"] },
  dot: { position: "absolute", bottom: 9, width: 8, height: 8, borderRadius: 4 },
  removeLabel: { ...fonts.bold, fontSize: 24, flexShrink: 1 },
});
