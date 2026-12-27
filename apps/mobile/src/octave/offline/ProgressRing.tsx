/**
 * Octave (mobile) — l'anneau qui se remplit pendant qu'un titre ou une collection part sur l'appareil. Seul le trait avance,
 * jamais la mise en page ; mouvement réduit : la valeur est posée. `color` : sur une image, le blanc.
 */
import { memo, useEffect } from "react";
import Animated, { ReduceMotion, useAnimatedProps, useSharedValue, withTiming } from "react-native-reanimated";
import Svg, { Circle } from "react-native-svg";
import { useSettledColor } from "@/kit";

const AnimatedCircle = Animated.createAnimatedComponent(Circle);

export const ProgressRing = memo(function ProgressRing({ fraction, size, stroke, color }: { fraction: number; size: number; stroke: number; color?: string }) {
  const key = useSettledColor("key");
  const track = useSettledColor("fill2");
  const radius = (size - stroke) / 2;
  const length = 2 * Math.PI * radius;
  const shown = useSharedValue(fraction);
  useEffect(() => {
    shown.value = withTiming(Math.max(0, Math.min(1, fraction)), { duration: 240, reduceMotion: ReduceMotion.System });
  }, [fraction, shown]);
  const props = useAnimatedProps(() => ({ strokeDashoffset: length * (1 - shown.value) }));
  const circle = { cx: size / 2, cy: size / 2, r: radius, strokeWidth: stroke, fill: "none" };
  return (
    <Svg width={size} height={size} style={{ transform: [{ rotate: "-90deg" }] }}>
      <Circle {...circle} stroke={track} />
      <AnimatedCircle {...circle} stroke={color ?? key} strokeLinecap="round" strokeDasharray={`${length} ${length}`} animatedProps={props} />
    </Svg>
  );
});
