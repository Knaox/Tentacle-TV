import { memo, useCallback, useEffect } from "react";
import { StyleSheet, View, type AccessibilityActionEvent, type LayoutChangeEvent, type StyleProp, type ViewStyle } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { runOnJS, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { LinearGradient } from "expo-linear-gradient";

import { haptic } from "@/utils/haptics";
import { THUMB_SHADOW, useSkin } from "../theme";
import { Fade } from "./Fade";
import { OFF, snap } from "./measures";

export interface SliderProps {
  value: number;
  min?: number;
  max?: number;
  /** Le pas ; 0 : continu. */
  step?: number;
  /** À chaque pas franchi, pendant le geste. */
  onChange?: (value: number) => void;
  /** Le doigt est levé : c'est là qu'on écrit. */
  onDone?: (value: number) => void;
  /** Ce qu'on règle, et sa valeur dite (« 1 h 40 »). */
  label: string;
  spoken?: string;
  /** Une piste à ses couleurs (les teintes) : elle remplace le remplissage. */
  track?: readonly [string, string, ...string[]];
  disabled?: boolean;
  style?: StyleProp<ViewStyle>;
}

const THUMB = 28;

/** Le curseur : la bille reste sous le doigt, la piste entière l'attire. Rien ne se remet en page pendant le geste. */
export const Slider = memo(function Slider({
  value, min = 0, max = 1, step = 0, onChange, onDone, label, spoken, track, disabled, style,
}: SliderProps) {
  const { styles, mode } = useSkin();
  const span = max - min || 1;
  /** La course de la bille, mesurée ; partagée, elle ne se perd pas si la mesure arrive tôt. */
  const run = useSharedValue(1);
  const part = useSharedValue((value - min) / span);
  const from = useSharedValue(0);
  const last = useSharedValue(value);
  const held = useSharedValue(false);
  // L'écran change la valeur (un thème choisi) : la bille y va, sauf si un doigt la tient.
  useEffect(() => {
    if (held.value) return;
    part.value = (value - min) / span;
    last.value = value;
  }, [value, min, span, part, last, held]);

  const change = useCallback((next: number) => {
    if (step > 0) haptic("select");
    onChange?.(next);
  }, [step, onChange]);
  const done = useCallback((next: number) => onDone?.(next), [onDone]);

  const pan = Gesture.Pan()
    .enabled(!disabled)
    // De côté, c'est la bille ; de haut en bas, c'est la page.
    .activeOffsetX([-4, 4])
    .failOffsetY([-14, 14])
    .onBegin(() => { held.value = true; from.value = part.value; })
    .onUpdate((event) => {
      part.value = Math.min(1, Math.max(0, from.value + event.translationX / run.value));
      const next = snap(min + part.value * span, min, max, step);
      if (next === last.value) return;
      last.value = next;
      runOnJS(change)(next);
    })
    .onEnd(() => { runOnJS(done)(last.value); })
    .onFinalize(() => {
      held.value = false;
      part.value = (last.value - min) / span;
    });
  const tap = Gesture.Tap().enabled(!disabled).onEnd((event) => {
    const next = snap(min + Math.min(1, Math.max(0, (event.x - THUMB / 2) / run.value)) * span, min, max, step);
    part.value = (next - min) / span;
    last.value = next;
    runOnJS(change)(next);
    runOnJS(done)(next);
  });

  const ball = useAnimatedStyle(() => ({ transform: [{ translateX: part.value * run.value }] }));
  const fill = useAnimatedStyle(() => ({ transform: [{ scaleX: part.value }] }));
  const measure = useCallback((event: LayoutChangeEvent) => { run.value = Math.max(1, event.nativeEvent.layout.width - THUMB); }, [run]);
  const nudge = useCallback((event: AccessibilityActionEvent) => {
    const by = (step || span / 20) * (event.nativeEvent.actionName === "increment" ? 1 : -1);
    const next = snap(value + by, min, max, step);
    onChange?.(next);
    onDone?.(next);
  }, [value, min, max, step, span, onChange, onDone]);

  return (
    <GestureDetector gesture={Gesture.Exclusive(pan, tap)}>
      <View
        accessible accessibilityRole="adjustable" accessibilityLabel={label} accessibilityState={{ disabled: !!disabled }}
        accessibilityValue={spoken ? { text: spoken } : { min, max, now: Math.round(value * 100) / 100 }}
        accessibilityActions={ACTIONS} onAccessibilityAction={nudge}
        onLayout={measure} style={[st.slider, style]}
      >
        <Fade disabled={disabled} off={OFF.mark} style={st.slider}>
        {track ? (
          <LinearGradient colors={track} start={LEFT} end={RIGHT} style={st.track} />
        ) : (
          <Animated.View style={[st.track, styles.fill.fill2]}>
            <Animated.View style={[st.fill, fill, styles.fill.key]} />
          </Animated.View>
        )}
        <Animated.View style={[st.thumb, { boxShadow: THUMB_SHADOW[mode] }, ball]} />
        </Fade>
      </View>
    </GestureDetector>
  );
});

const ACTIONS = [{ name: "increment" }, { name: "decrement" }];
const LEFT = { x: 0, y: 0.5 };
const RIGHT = { x: 1, y: 0.5 };

const st = StyleSheet.create({
  slider: { height: 44, justifyContent: "center" },
  track: { height: 6, borderRadius: 3, overflow: "hidden" },
  fill: { ...StyleSheet.absoluteFillObject, transformOrigin: "left" },
  thumb: { position: "absolute", left: 0, top: 8, width: THUMB, height: THUMB, borderRadius: THUMB / 2, backgroundColor: "#ffffff" },
});
