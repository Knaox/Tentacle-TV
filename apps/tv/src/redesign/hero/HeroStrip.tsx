import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { ProgressBar } from "../controls/ProgressBar";
import { FocusFrame } from "../focus/FocusFrame";
import { useFocusProgress } from "../focus/useFocusProgress";
import { focusScale } from "../render/focusScale";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import type { HeroStripItem } from "./heroTypes";
import { STRIP } from "./sceneLayout";

/**
 * La BANDE au bas de la scène (artefact « Mue TV », `.stl`) : les titres de
 * la rotation, en vignettes, avec ce qu'il reste à voir. Elle DIT où en est la
 * bannière, elle ne se focalise pas : la bannière est une seule cible (tv-core
 * `hero/heroNav.ts`), DROITE et GAUCHE la tournent, et le cadre blanc suit.
 * Sans le focus, le titre de la scène reste seul en pleine encre.
 */
export const HeroStrip = memo(function HeroStrip({ items, current, focused }: {
  items: readonly HeroStripItem[];
  current: number;
  focused: boolean;
}) {
  return (
    <View style={styles.line} pointerEvents="none">
      {items.map((item, index) => (
        <Tile key={item.id} item={item} current={index === current} focused={focused && index === current} />
      ))}
    </View>
  );
});

/** La vignette visée grandit un peu sur Apple TV ; sur Android TV, le cadre seul. */
const LIFT = focusScale(1.07) - 1;

const Tile = memo(function Tile({ item, current, focused }: { item: HeroStripItem; current: boolean; focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: 1 + LIFT * p.value }] }));
  return (
    <View collapsable={false} style={[styles.tile, focused && styles.front]}>
      <Animated.View style={lift}>
        <View style={[styles.image, { backgroundColor: skin.bg2 }]}>
          {item.imageUri ? <Image source={{ uri: item.imageUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : null}
          {item.progress !== undefined ? <ProgressBar value={item.progress} style={styles.bar} /> : null}
        </View>
        <FocusFrame progress={p} radius={STRIP.radius} />
      </Animated.View>
      <View style={styles.label}>
        <Text style={[styles.title, { color: current ? skin.ink : skin.ink2 }]} numberOfLines={1}>{item.title}</Text>
        {item.note ? <Text style={[styles.note, { color: skin.ink3 }]} numberOfLines={1}>{item.note}</Text> : null}
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  line: { flexDirection: "row", gap: STRIP.gap },
  tile: { width: STRIP.width },
  front: { zIndex: 2 },
  image: { width: STRIP.width, height: STRIP.height, borderRadius: STRIP.radius, overflow: "hidden" },
  bar: { position: "absolute", left: STRIP.barInset, right: STRIP.barInset, bottom: STRIP.barInset },
  label: { flexDirection: "row", justifyContent: "space-between", gap: 12, marginTop: STRIP.labelGap, height: STRIP.labelHeight },
  title: { ...fonts.semibold, fontSize: 24, lineHeight: 34, flexShrink: 1 },
  note: { ...fonts.semibold, fontSize: 24, lineHeight: 34, fontVariant: ["tabular-nums"] },
});
