import { memo } from "react";
import { StyleSheet, View, type DimensionValue, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";

import { useSkin } from "../theme";

export interface ProgressProps {
  /** De 0 à 1 ; une valeur partagée pour ce qui avance en direct, sans rendu React. */
  value: number | SharedValue<number>;
  height?: number;
  /** Sur une image : blanc, et sa piste aussi. */
  onPicture?: boolean;
  /** Ce qui avance, pour VoiceOver. Sans lui, la barre se tait : la carte qui la porte dit déjà le temps restant. */
  label?: string;
  style?: StyleProp<ViewStyle>;
}

const bound = (value: number) => {
  "worklet";
  return Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 0;
};

/** L'avancement : une barre fine. Elle s'étire, elle ne change jamais de mise en page. */
export const Progress = memo(function Progress({ value, height = 4, onPicture, label, style }: ProgressProps) {
  const { styles } = useSkin();
  const fixed = typeof value === "number";
  const said = fixed ? Math.round(bound(value) * 100) : undefined;
  const ink = onPicture ? st.white : styles.fill.key;
  const bar = [st.bar, { borderRadius: height / 2 }];
  return (
    <Animated.View
      accessible={!!label}
      accessibilityRole={label ? "progressbar" : undefined}
      accessibilityLabel={label}
      accessibilityValue={label && said !== undefined ? { min: 0, max: 100, now: said } : undefined}
      style={[{ height, borderRadius: height / 2 }, st.track, style, onPicture ? st.whiteTrack : styles.fill.fill2]}
    >
      {fixed ? <Animated.View style={[bar, { transform: [{ scaleX: bound(value) }] }, ink]} /> : <LiveBar value={value} bar={bar} ink={ink} />}
    </Animated.View>
  );
});

function LiveBar({ value, bar, ink }: { value: SharedValue<number>; bar: StyleProp<ViewStyle>; ink: StyleProp<ViewStyle> }) {
  const move = useAnimatedStyle(() => ({ transform: [{ scaleX: bound(value.value) }] }));
  return <Animated.View style={[bar, move, ink]} />;
}

/** Des parts côte à côte : la place d'un appareil, les épisodes d'une saison. */
export const SplitProgress = memo(function SplitProgress({ values, height = 4 }: { values: readonly number[]; height?: number }) {
  return (
    <View style={st.split}>
      {values.map((value, i) => <Progress key={i} value={value} height={height} style={st.part} />)}
    </View>
  );
});

/** L'avancement posé au bas d'une image. */
export const PictureProgress = memo(function PictureProgress({ value, inset = 10 }: { value: number; inset?: DimensionValue }) {
  return <Progress value={value} onPicture style={[st.onPicture, { left: inset, right: inset }]} />;
});

const st = StyleSheet.create({
  track: { overflow: "hidden" },
  bar: { ...StyleSheet.absoluteFillObject, transformOrigin: "left" },
  white: { backgroundColor: "#ffffff" },
  whiteTrack: { backgroundColor: "rgba(255, 255, 255, 0.32)" },
  split: { flexDirection: "row", gap: 6 },
  part: { flex: 1 },
  onPicture: { position: "absolute", bottom: 9 },
});
