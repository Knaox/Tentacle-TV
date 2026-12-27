import { memo, useCallback, useEffect } from "react";
import { ScrollView, StyleSheet, View, type LayoutChangeEvent, type StyleProp, type ViewStyle } from "react-native";
import Animated, { Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withTiming } from "react-native-reanimated";

import { haptic } from "@/utils/haptics";
import { Icon, type IconName } from "../icons/Icon";
import { Txt } from "../text/Txt";
import { BALL_SHADOW, useGutters, useSkin } from "../theme";
import { Fade } from "./Fade";
import { glassInks } from "./glassTint";
import { OFF } from "./measures";
import { Press, reach } from "./Press";

const EASE = Easing.bezier(0.23, 1, 0.32, 1);

export interface ChipProps {
  children: string;
  on?: boolean;
  icon?: IconName;
  onPress?: () => void;
}

/** Une puce. Allumée : l'encre pleine, le texte de la page. */
export const Chip = memo(function Chip({ children, on = false, icon, onPress }: ChipProps) {
  const { styles } = useSkin();
  const press = useCallback(() => {
    if (!on) haptic("select");
    onPress?.();
  }, [on, onPress]);
  return (
    <Press role="tab" state={{ selected: on }} label={children} onPress={press} hitSlop={reach(36)}>
      <Animated.View key={String(on)} style={[st.chip, on ? styles.fill.ink : styles.fill.fill]}>
        {icon ? <Icon name={icon} size={15} tone={on ? "bg" : "ink2"} /> : null}
        <Txt kind="chip" tone={on ? "bg" : "ink2"} lines={1}>{children}</Txt>
      </Animated.View>
    </Press>
  );
});

export interface Choice<K extends string> {
  key: K;
  label: string;
  icon?: IconName;
}

interface ChoiceProps<K extends string> {
  options: readonly Choice<K>[];
  value: K;
  onChange: (key: K) => void;
  /** Ce qu'on choisit : « Trier par », pour VoiceOver. */
  label?: string;
}

/** Des puces dont une est choisie : elles glissent jusqu'aux bords de l'écran, ou se replient (`wrap`). */
export function Chips<K extends string>({ options, value, onChange, label, wrap }: ChoiceProps<K> & { wrap?: boolean }) {
  const { left, right } = useGutters();
  const chips = options.map((one) => (
    <Chip key={one.key} on={one.key === value} icon={one.icon} onPress={() => onChange(one.key)}>{one.label}</Chip>
  ));
  if (wrap) return <View accessibilityRole="tablist" accessibilityLabel={label} style={st.wrapped}>{chips}</View>;
  return (
    <ScrollView
      horizontal
      accessibilityRole="tablist"
      accessibilityLabel={label}
      showsHorizontalScrollIndicator={false}
      keyboardShouldPersistTaps="handled"
      style={[st.chips, { marginLeft: -left, marginRight: -right }]}
      contentContainerStyle={{ gap: 8, paddingLeft: left, paddingRight: right, paddingVertical: 4 }}
    >
      {chips}
    </ScrollView>
  );
}

/** Deux à quatre choix côte à côte : la pastille glisse de l'un à l'autre. */
export function Segmented<K extends string>({ options, value, onChange, label, style }: ChoiceProps<K> & { style?: StyleProp<ViewStyle> }) {
  const { styles, mode } = useSkin();
  const rest = glassInks(mode).word;
  const still = useReducedMotion();
  const index = Math.max(0, options.findIndex((one) => one.key === value));
  const place = useSharedValue(index);
  useEffect(() => {
    place.value = still ? index : withTiming(index, { duration: 360, easing: EASE });
  }, [index, place, still]);
  // La largeur d'un segment est une valeur PARTAGÉE, et la pastille toujours montée : mesurée par React, elle arrivait
  // parfois avant que la pastille soit connue du fil d'interface, et la laissait sur le premier choix (vu sur Android).
  const part = useSharedValue(0);
  const thumb = useAnimatedStyle(() => ({ opacity: part.value > 0 ? 1 : 0, transform: [{ translateX: place.value * part.value }] }));
  const measure = useCallback((event: LayoutChangeEvent) => {
    part.value = Math.max(0, event.nativeEvent.layout.width - 6) / options.length;
  }, [part, options.length]);
  return (
    <Animated.View accessibilityRole="tablist" accessibilityLabel={label} onLayout={measure} style={[st.segmented, style, styles.fill.fill]}>
      <View pointerEvents="none" style={st.lane}>
        <Animated.View style={[st.thumb, { width: `${100 / options.length}%` }, thumb, styles.fill.ink]} />
      </View>
      {options.map((one, i) => (
        <Press
          key={one.key} role="tab" state={{ selected: i === index }} label={one.label} hitSlop={VERTICAL} scale={0.97}
          onPress={() => { if (i !== index) { haptic("select"); onChange(one.key); } }}
          style={st.segment}
        >
          {one.icon ? <Icon name={one.icon} size={15} tone={i === index ? "bg" : "ink2"} /> : null}
          <Txt kind="chip" tone={i === index ? "bg" : rest} lines={1} maxFontSizeMultiplier={1.15} style={st.segmentText}>{one.label}</Txt>
        </Press>
      ))}
    </Animated.View>
  );
}
const VERTICAL = { top: 4, bottom: 4 };

export interface SwitchProps {
  on: boolean;
  onChange: (on: boolean) => void;
  label: string;
  disabled?: boolean;
}

/** L'interrupteur. Dans une ligne de réglage, c'est la LIGNE qui s'appuie (`SwitchRow`). */
export const Switch = memo(function Switch({ on, onChange, label, disabled }: SwitchProps) {
  return (
    <Press role="switch" state={{ checked: on }} label={label} disabled={disabled} pales={false} scale={1} hitSlop={6} onPress={() => { haptic("select"); onChange(!on); }}>
      <SwitchFace on={on} disabled={disabled} />
    </Press>
  );
});

/** Son dessin : la piste se remplit de la couleur vive, la bille glisse. */
export const SwitchFace = memo(function SwitchFace({ on, disabled }: { on: boolean; disabled?: boolean }) {
  const { styles, mode } = useSkin();
  const still = useReducedMotion();
  const place = useSharedValue(on ? 1 : 0);
  useEffect(() => {
    place.value = still ? Number(on) : withTiming(on ? 1 : 0, { duration: 280, easing: EASE });
  }, [on, place, still]);
  const ball = useAnimatedStyle(() => ({ transform: [{ translateX: place.value * 20 }] }));
  const lit = useAnimatedStyle(() => ({ opacity: place.value }));
  return (
    <Fade disabled={disabled} off={OFF.mark}>
      <Animated.View style={[st.track, styles.fill.fill2]}>
        <Animated.View style={[StyleSheet.absoluteFill, st.lit, lit, styles.fill.key]} />
        <Animated.View style={[st.ball, { boxShadow: BALL_SHADOW[mode] }, ball]} />
      </Animated.View>
    </Fade>
  );
});

const st = StyleSheet.create({
  chip: { flexDirection: "row", alignItems: "center", gap: 7, height: 36, maxWidth: 280, paddingHorizontal: 15, borderRadius: 18 },
  chips: { flexGrow: 0, marginVertical: -4 },
  wrapped: { flexDirection: "row", flexWrap: "wrap", gap: 8 },
  segmented: { flexDirection: "row", padding: 3, borderRadius: 21 },
  lane: { position: "absolute", left: 3, right: 3, top: 3, bottom: 3 },
  thumb: { height: "100%", borderRadius: 18 },
  segment: { flex: 1, flexDirection: "row", gap: 6, height: 36, alignItems: "center", justifyContent: "center", paddingHorizontal: 8 },
  segmentText: { flexShrink: 1 },
  track: { width: 52, height: 32, borderRadius: 16, justifyContent: "center" },
  lit: { borderRadius: 16 },
  ball: { width: 26, height: 26, marginLeft: 3, borderRadius: 13, backgroundColor: "#ffffff" },
});
