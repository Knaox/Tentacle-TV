import { memo, useCallback } from "react";
import { StyleSheet, View, type AccessibilityActionEvent } from "react-native";

import { haptic } from "@/utils/haptics";
import { Icon } from "../icons/Icon";
import { Fade } from "./Fade";
import { OFF } from "./measures";
import { Press } from "./Press";

export interface RateStarsProps {
  /** De 0 (pas noté) à `count`. */
  value: number;
  count?: number;
  onRate: (value: number) => void;
  /** « Votre note », et la note dite : « 4 étoiles sur 5 ». */
  label: string;
  spoken?: string;
  disabled?: boolean;
}

const ACTIONS = [{ name: "increment" }, { name: "decrement" }];

/** Votre note : on touche une étoile ; toucher la même l'efface. VoiceOver la règle en balayant. */
export const RateStars = memo(function RateStars({ value, count = 5, onRate, label, spoken, disabled }: RateStarsProps) {
  const rate = useCallback((next: number) => { haptic("select"); onRate(next); }, [onRate]);
  const nudge = useCallback((event: AccessibilityActionEvent) => {
    rate(Math.min(count, Math.max(0, value + (event.nativeEvent.actionName === "increment" ? 1 : -1))));
  }, [rate, value, count]);
  return (
    <View
      accessible accessibilityRole="adjustable" accessibilityLabel={label} accessibilityState={{ disabled: !!disabled }}
      accessibilityValue={{ min: 0, max: count, now: value, text: spoken }} accessibilityActions={ACTIONS} onAccessibilityAction={nudge}
      style={st.stars}
    >
      {Array.from({ length: count }, (_, i) => i + 1).map((star) => {
        const lit = star <= value;
        return (
          <Press key={star} disabled={disabled} pales={false} scale={0.85} onPress={() => rate(star === value ? 0 : star)} style={st.star}>
            <Fade disabled={disabled} off={OFF.mark}><Icon name={lit ? "star-fill" : "star-regular"} size={24} tone={lit ? "star" : "ink3"} /></Fade>
          </Press>
        );
      })}
    </View>
  );
});

const st = StyleSheet.create({
  stars: { flexDirection: "row", marginLeft: -10 },
  star: { width: 44, height: 44, alignItems: "center", justifyContent: "center" },
});
