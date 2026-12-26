import { memo, useEffect } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated, {
  cancelAnimation, Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withDelay, withRepeat, withTiming,
} from "react-native-reanimated";

import { useCoreScreenActive } from "@tentacle-tv/api-client";
import { Icon } from "../icons/Icon";
import { useSkin, type TextRole } from "../theme";

/** Un geste en cours, dans un bouton ou au bout d'une ligne. Il n'existe que le temps d'attendre, et s'arrête sous un écran qui le recouvre. */
export const Spinner = memo(function Spinner({ size = 22, tone = "ink", color }: { size?: number; tone?: TextRole; color?: string }) {
  const turn = useSharedValue(0);
  const seen = useCoreScreenActive();
  useEffect(() => {
    if (!seen) return undefined;
    turn.value = withRepeat(withTiming(1, { duration: 800, easing: Easing.linear }), -1);
    return () => cancelAnimation(turn);
  }, [turn, seen]);
  const style = useAnimatedStyle(() => ({ transform: [{ rotate: `${turn.value * 360}deg` }] }));
  return <Animated.View style={[{ width: size, height: size }, style]}><Icon name="circle_notch-bold" size={size} tone={tone} color={color} /></Animated.View>;
});

interface BoneProps {
  width?: number | `${number}%`;
  height: number;
  radius?: number;
  /** Le rang dans la page : chaque pièce respire un peu après la précédente. */
  rank?: number;
  style?: StyleProp<ViewStyle>;
}

/** La place d'une chose qui arrive, à SA taille : rien ne saute quand elle paraît. Elle respire doucement, et s'arrête avec l'attente. */
export const Bone = memo(function Bone({ width = "100%", height, radius = 12, rank = 0, style }: BoneProps) {
  const { styles } = useSkin();
  const still = useReducedMotion();
  const breath = useSharedValue(1);
  // Recouverte, la page ne se dessine pas : elle ne respire pas non plus.
  const seen = useCoreScreenActive();
  useEffect(() => {
    if (still || !seen) return undefined;
    breath.value = withDelay(rank * 80, withRepeat(withTiming(0.45, { duration: 900, easing: Easing.inOut(Easing.quad) }), -1, true));
    return () => cancelAnimation(breath);
  }, [breath, rank, still, seen]);
  const motion = useAnimatedStyle(() => ({ opacity: breath.value }));
  return <Animated.View style={[{ width, height, borderRadius: radius }, style, styles.fill.fill2, motion]} />;
});

/** L'attente d'une rangée d'affiches (ou de cartes larges). */
export const WaitingRail = memo(function WaitingRail({ count = 4, width, height }: { count?: number; width: number; height: number }) {
  return (
    <View style={st.rail} accessible={false} importantForAccessibility="no-hide-descendants" accessibilityElementsHidden>
      {Array.from({ length: count }, (_, i) => (
        <View key={i} style={{ width }}>
          <Bone height={height} rank={i} />
          <Bone height={12} width="72%" radius={6} rank={i} style={st.name} />
        </View>
      ))}
    </View>
  );
});

const st = StyleSheet.create({
  rail: { flexDirection: "row", gap: 12, overflow: "hidden" },
  name: { marginTop: 10 },
});
