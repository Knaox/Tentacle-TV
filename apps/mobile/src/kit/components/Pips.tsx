import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";

const DOT = 6;
const GAP = 5;
/** Ce que la pastille du moment prend de plus qu'un point. */
const MORE = 12;

/** Où l'on en est dans une suite : une pastille glisse sous le doigt, les points s'écartent devant elle. */
export const Pips = memo(function Pips({ count, place, label }: { count: number; place: SharedValue<number>; label?: string }) {
  const dots = useMemo(() => Array.from({ length: count }, (_, i) => i), [count]);
  const pill = useAnimatedStyle(() => ({ transform: [{ translateX: Math.min(count - 1, Math.max(0, place.value)) * (DOT + GAP) }] }), [count]);
  if (count < 2) return null;
  return (
    <View style={{ width: count * (DOT + GAP) - GAP + MORE, height: DOT }} accessible={!!label} accessibilityLabel={label}>
      {dots.map((index) => <Pip key={index} index={index} place={place} />)}
      <Animated.View style={[st.pip, st.pill, pill]} />
    </View>
  );
});

function Pip({ index, place }: { index: number; place: SharedValue<number> }) {
  const style = useAnimatedStyle(() => ({
    transform: [{ translateX: index * (DOT + GAP) + MORE * Math.min(1, Math.max(0, index - place.value)) }],
  }), [index]);
  return <Animated.View style={[st.pip, st.dot, style]} />;
}

const st = StyleSheet.create({
  pip: { position: "absolute", left: 0, top: 0, height: DOT, borderRadius: DOT / 2 },
  dot: { width: DOT, backgroundColor: "rgba(255, 255, 255, 0.36)" },
  pill: { width: DOT + MORE, backgroundColor: "#ffffff" },
});
