import { memo } from "react";
import { StyleSheet, Text } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { focusScale } from "../../render/focusScale";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";

/**
 * Un cran de l'échelle (`RatingRuler`, artefact « Mue TV », `.rk`) : sa valeur
 * seule, « 7 » ; au bout, « Retirer la note » en toutes lettres. Au focus, un
 * rond (une pilule) BLANC à l'encre sombre ; sur Apple TV, il grandit un peu.
 */

export const RULER_CELL = { size: 84, gap: 10 } as const;

/** De part et d'autre d'un libellé en toutes lettres. */
const WIDE_PAD = 28;
const LIFT = focusScale(1.06) - 1;

interface RulerCellProps {
  focusKey: string;
  /** Ce qui s'écrit : « 7 », « Retirer la note ». */
  text: string;
  /** Un libellé en toutes lettres : une pilule à sa largeur, le corps plus petit. */
  wide?: boolean;
  /** Le libellé dit (« Noter 7 sur 10 »). */
  label: string;
  /** L'échelle attend sa note. */
  disabled?: boolean;
  onPress?: () => void;
  onFocusChange: (focused: boolean) => void;
  /** La largeur du cran, une fois son libellé mesuré. */
  onWidth?: (width: number) => void;
}

export const RulerCell = memo(function RulerCell({ focusKey, text, wide = false, label, disabled, onPress, onFocusChange, onWidth }: RulerCellProps) {
  return (
    <FocusTarget focusKey={focusKey} onPress={onPress} onFocusChange={onFocusChange} disabled={disabled} accessibilityLabel={label}>
      {(focused) => <Face text={text} wide={wide} focused={focused} onWidth={onWidth} />}
    </FocusTarget>
  );
});

function Face({ text, wide, focused, onWidth }: Pick<RulerCellProps, "text" | "wide" | "onWidth"> & { focused: boolean }) {
  const { ink2 } = useSkin();
  const p = useFocusProgress(focused);
  const grow = useAnimatedStyle(() => ({ transform: [{ scale: 1 + LIFT * p.value }] }));
  return (
    <Animated.View style={[styles.cell, wide && styles.wide, focused && styles.focused, grow]}>
      <Text
        style={[styles.value, wide && styles.words, { color: focused ? FOCUS_INK : ink2 }]}
        numberOfLines={1}
        onLayout={onWidth ? (event) => onWidth(event.nativeEvent.layout.width + 2 * WIDE_PAD) : undefined}
      >
        {text}
      </Text>
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  cell: { width: RULER_CELL.size, height: RULER_CELL.size, borderRadius: RULER_CELL.size / 2, borderCurve: "circular", alignItems: "center", justifyContent: "center" },
  wide: { width: undefined, paddingHorizontal: WIDE_PAD },
  focused: { backgroundColor: FOCUS_WHITE },
  value: { ...fonts.text[700], fontSize: 32, fontVariant: ["tabular-nums"] },
  words: { fontSize: 24 },
});
