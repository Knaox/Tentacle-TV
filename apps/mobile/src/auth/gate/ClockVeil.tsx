import { useMemo } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle, useDerivedValue, withTiming, type SharedValue } from "react-native-reanimated";
import { SkinFade } from "@/kit";

/** Ce que le voile dépasse sous l'heure, en s'éteignant. */
const TAIL = 14;
/** Le défilement au bout duquel il est posé. */
const SPAN = 12;
const ALPHAS = [1, 1, 0] as const;

interface ClockVeilProps {
  top: number;
  scrollY: SharedValue<number>;
  /** Clavier ouvert : la page est au plus court, le chapeau de la mascotte dépasse sous l'heure même sans défiler. */
  typing: boolean;
}

/** Sous l'heure et l'îlot, la couleur de la page : une porte qui défile s'y efface, elle ne s'y mêle pas. Absent au repos. */
export function ClockVeil({ top, scrollY, typing }: ClockVeilProps) {
  const height = top + TAIL;
  const at = useMemo(() => [0, top / height, 1] as const, [top, height]);
  const short = useDerivedValue(() => withTiming(typing ? 1 : 0, { duration: 200 }), [typing]);
  const shown = useAnimatedStyle(() => ({ opacity: Math.min(1, Math.max(short.value, scrollY.value / SPAN)) }), [scrollY, short]);
  return (
    <Animated.View pointerEvents="none" style={[st.veil, { height }, shown]}>
      <SkinFade role="bg" alphas={ALPHAS} at={at} style={StyleSheet.absoluteFill} />
    </Animated.View>
  );
}

const st = StyleSheet.create({ veil: { position: "absolute", top: 0, left: 0, right: 0 } });
