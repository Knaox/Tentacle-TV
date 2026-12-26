import { memo, useEffect } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, withSequence, withTiming } from "react-native-reanimated";
import { useSkin } from "@/kit";
import { springTo } from "@/kit/motion";

/** Les quatre points : pleins à mesure qu'on tape. Un refus les secoue une fois, et ils se vident. */
export const PinDots = memo(function PinDots({ count, refusals, label }: { count: number; refusals: number; label: string }) {
  const shake = useSharedValue(0);
  useEffect(() => {
    if (refusals > 0) shake.value = withSequence(...[-9, 8, -6, 4, 0].map((x) => withTiming(x, { duration: 55 })));
  }, [refusals, shake]);
  const move = useAnimatedStyle(() => ({ transform: [{ translateX: shake.value }] }));
  return (
    <Animated.View accessible accessibilityLiveRegion="polite" accessibilityLabel={label} style={[st.dots, move]}>
      {[0, 1, 2, 3].map((i) => <Dot key={i} on={i < count} />)}
    </Animated.View>
  );
});

function Dot({ on }: { on: boolean }) {
  const { styles } = useSkin();
  const full = useSharedValue(on ? 1 : 0);
  useEffect(() => { full.value = springTo(on ? 1 : 0, "card"); }, [on, full]);
  const grow = useAnimatedStyle(() => ({ opacity: Math.min(1, full.value * 2), transform: [{ scale: 0.4 + full.value * 0.75 }] }));
  return (
    <View style={st.dot}>
      <Animated.View style={[StyleSheet.absoluteFill, st.fill, styles.fill.ink]} />
      <Animated.View style={[st.hole, styles.fill.bg]} />
      <Animated.View style={[StyleSheet.absoluteFill, st.fill, styles.fill.ink, grow]} />
    </View>
  );
}

const st = StyleSheet.create({
  dots: { flexDirection: "row", gap: 18, justifyContent: "center" },
  dot: { width: 15, height: 15 },
  hole: { position: "absolute", top: 2, right: 2, bottom: 2, left: 2, borderRadius: 6 },
  fill: { borderRadius: 8 },
});
