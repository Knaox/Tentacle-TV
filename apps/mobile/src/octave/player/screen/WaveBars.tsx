/**
 * La vague en barres : celles d'hier dessous, celles d'aujourd'hui dessus, dans un cadre qui les découvre. Avancer ne
 * déplace que ce cadre, sur le fil d'interface : ni mise en page, ni rendu, même le doigt posé.
 */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { useSkin } from "@/kit";
import { waveShape } from "./waveShape";

const GAP = 2;

interface WaveBarsProps {
  /** La graine : le titre. */
  seed: string;
  bars: number;
  width: number;
  height: number;
  /** Combien de barres sont passées. */
  played: SharedValue<number>;
}

export const WaveBars = memo(function WaveBars({ seed, bars, width, height, played }: WaveBarsProps) {
  const heights = useMemo(() => waveShape(seed, bars).map((part) => Math.max(3, Math.round(part * height))), [seed, bars, height]);
  const step = (width + GAP) / bars;
  const window = useAnimatedStyle(() => ({ transform: [{ translateX: Math.min(0, played.value * step - width - GAP) }] }), [step, width]);
  const still = useAnimatedStyle(() => ({ transform: [{ translateX: -Math.min(0, played.value * step - width - GAP) }] }), [step, width]);
  const row = { width, height };
  return (
    <View pointerEvents="none" style={row}>
      <Row heights={heights} on={false} style={row} />
      <View style={[StyleSheet.absoluteFill, st.clip]}>
        <Animated.View style={[row, st.clip, window]}>
          <Animated.View style={[row, still]}><Row heights={heights} on style={row} /></Animated.View>
        </Animated.View>
      </View>
    </View>
  );
});

const Row = memo(function Row({ heights, on, style }: { heights: readonly number[]; on: boolean; style: { width: number; height: number } }) {
  const { styles } = useSkin();
  const ink = on ? styles.fill.key : styles.fill.fill2;
  return (
    <View style={[st.row, style]}>
      {heights.map((height, i) => <Animated.View key={i} style={[st.bar, { height }, ink]} />)}
    </View>
  );
});

const st = StyleSheet.create({
  clip: { overflow: "hidden" },
  row: { flexDirection: "row", alignItems: "center", gap: GAP },
  bar: { flex: 1, borderRadius: 2 },
});
