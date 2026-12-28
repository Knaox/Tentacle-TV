import { memo, useCallback, useEffect, useRef } from "react";
import { StyleSheet, type LayoutChangeEvent } from "react-native";
import Animated, { useAnimatedScrollHandler, useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { Chip, useGutters } from "@/kit";
import { useCalm } from "@/kit/motion";
import { chipLight, chipOffset } from "./seasonChipsPlace";

interface Season {
  key: string;
  label: string;
}

interface Props {
  seasons: readonly Season[];
  value: string;
  onChange: (key: string) => void;
  label: string;
}

/**
 * Les saisons, en puces. Celle qu'on regarde est tout entière dans la vue dès l'ouverture, et une puce qui passe le bord du
 * panneau s'efface en y arrivant : jamais un mot tranché net.
 */
export const SeasonChips = memo(function SeasonChips({ seasons, value, onChange, label }: Props) {
  const { left, right } = useGutters();
  const calm = useCalm();
  const list = useRef<Animated.ScrollView>(null);
  const places = useRef(new Map<string, { x: number; width: number }>());
  const room = useRef(0);
  const placed = useRef(false);
  const view = useSharedValue(0);
  const at = useSharedValue(0);

  const bring = useCallback(() => {
    const chip = places.current.get(value);
    if (!chip || !room.current) return;
    const content = Math.max(...[...places.current.values()].map((one) => one.x + one.width)) + right;
    // Au premier dessin, elle y est déjà ; ensuite, elle y glisse.
    list.current?.scrollTo({ x: chipOffset(chip, room.current, content), animated: placed.current && !calm });
    placed.current = true;
  }, [value, right, calm]);
  useEffect(bring, [bring]);

  const measure = useCallback((key: string, x: number, width: number) => {
    places.current.set(key, { x, width });
    if (!placed.current && places.current.size === seasons.length) bring();
  }, [bring, seasons.length]);
  const onScroll = useAnimatedScrollHandler((event) => { at.value = event.contentOffset.x; });
  return (
    <Animated.ScrollView
      ref={list}
      horizontal
      accessibilityRole="tablist"
      accessibilityLabel={label}
      showsHorizontalScrollIndicator={false}
      onScroll={onScroll}
      scrollEventThrottle={16}
      onLayout={(event) => { room.current = event.nativeEvent.layout.width; view.value = room.current; if (!placed.current) bring(); }}
      style={[st.chips, { marginLeft: -left, marginRight: -right }]}
      contentContainerStyle={{ gap: 8, paddingLeft: left, paddingRight: right, paddingVertical: 4 }}
    >
      {seasons.map((season) => (
        <SeasonChip key={season.key} season={season} on={season.key === value} at={at} view={view} onMeasure={measure} onChange={onChange} />
      ))}
    </Animated.ScrollView>
  );
});

function SeasonChip({ season: { key, label }, on, at, view, onMeasure, onChange }: {
  season: Season; on: boolean; at: SharedValue<number>; view: SharedValue<number>;
  onMeasure: (key: string, x: number, width: number) => void; onChange: (key: string) => void;
}) {
  const x = useSharedValue(0);
  const width = useSharedValue(0);
  const onLayout = useCallback((event: LayoutChangeEvent) => {
    const { layout } = event.nativeEvent;
    x.value = layout.x;
    width.value = layout.width;
    onMeasure(key, layout.x, layout.width);
  }, [key, onMeasure, x, width]);
  const light = useAnimatedStyle(() => ({ opacity: chipLight(x.value - at.value, width.value, view.value) }));
  return (
    <Animated.View onLayout={onLayout} style={light}>
      <Chip on={on} onPress={() => onChange(key)}>{label}</Chip>
    </Animated.View>
  );
}

const st = StyleSheet.create({ chips: { flexGrow: 0, marginVertical: -4 } });
