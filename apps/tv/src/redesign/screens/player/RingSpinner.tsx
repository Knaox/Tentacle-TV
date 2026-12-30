import { memo, useEffect } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { cancelAnimation, Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withRepeat, withTiming } from "react-native-reanimated";
import { white } from "../../theme/tokens";

/**
 * L'attente du lecteur : un anneau fin dont un quart, blanc, tourne. Le seul
 * mouvement sans fin du lecteur : il n'existe que le temps d'une attente, et
 * ne tourne qu'une vue de 64 points.
 */

const SIZE = 64;
const LINE = 5;
const TURN_MS = 900;

export const RingSpinner = memo(function RingSpinner() {
  const reduced = useReducedMotion();
  const turn = useSharedValue(0);
  useEffect(() => {
    if (reduced) return undefined;
    turn.value = withRepeat(withTiming(1, { duration: TURN_MS, easing: Easing.linear }), -1);
    return () => cancelAnimation(turn);
  }, [reduced, turn]);
  const spin = useAnimatedStyle(() => ({ transform: [{ rotate: `${turn.value * 360}deg` }] }));
  return (
    <View pointerEvents="none" style={styles.box}>
      <Animated.View style={[styles.ring, spin]} />
    </View>
  );
});

const styles = StyleSheet.create({
  box: { width: SIZE, height: SIZE },
  ring: { width: SIZE, height: SIZE, borderRadius: SIZE / 2, borderWidth: LINE, borderColor: white(0.2), borderTopColor: "#fff" },
});
