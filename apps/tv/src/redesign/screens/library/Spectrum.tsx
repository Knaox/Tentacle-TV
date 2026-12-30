import { memo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { SPECTRUM, spectrumBarOf } from "@tentacle-tv/tv-core";
import { useMotion } from "../../motion/useMotion";
import { WALL } from "./wallLayout";
import { useWallIndex, type WallToldSource } from "./wallTold";

/**
 * LE SPECTRE d'une bibliothèque rangée par couleur (artefact « Mue TV »,
 * `.spec`) : une barre par titre — plusieurs titres par barre dans une grande
 * bibliothèque (tv-core `library/spectrum`) —, celle du titre visé plus haute.
 *
 * Les barres au repos sont immobiles, dessinées une fois. Seule la barre visée
 * vit : elle monte pendant que la précédente retombe, d'une seule
 * transformation. Un pas du focus ne redessine rien d'autre.
 */
export interface SpectrumProps {
  /** La couleur de chaque barre. */
  colors: readonly string[];
  /** Les titres du mur. */
  count: number;
  source: WallToldSource;
}

export const Spectrum = memo(function Spectrum({ colors, count, source }: SpectrumProps) {
  return (
    <View style={styles.spectrum} pointerEvents="none">
      <Bars colors={colors} />
      <Lit colors={colors} count={count} source={source} />
    </View>
  );
});

const Bars = memo(function Bars({ colors }: { colors: readonly string[] }) {
  return (
    <View style={styles.bars}>
      {colors.map((color, bar) => <View key={bar} style={[styles.bar, { backgroundColor: color }]} />)}
    </View>
  );
});

/** La barre visée, et celle qu'elle remplace le temps de sa descente. */
function Lit({ colors, count, source }: SpectrumProps) {
  const bar = spectrumBarOf(useWallIndex(source), count, colors.length);
  const last = useRef({ now: bar, before: -1 });
  if (last.current.now !== bar) last.current = { now: bar, before: last.current.now };
  const { before } = last.current;
  const width = (SPECTRUM.width - SPECTRUM.gap * (colors.length - 1)) / colors.length;
  return (
    <>
      {[before, bar].map((at) => (colors[at] ? <Tall key={at} on={at === bar} color={colors[at]} left={at * (width + SPECTRUM.gap)} width={width} /> : null))}
    </>
  );
}

const RISE_MS = 200;
const LOW = SPECTRUM.rest / SPECTRUM.height;

function Tall({ on, color, left, width }: { on: boolean; color: string; left: number; width: number }) {
  const p = useMotion(on, RISE_MS);
  // Elle pousse depuis le bas : la barre au repos est dessous, de la même couleur.
  const grow = useAnimatedStyle(() => ({ transform: [{ scaleY: LOW + (1 - LOW) * p.value }] }));
  return <Animated.View style={[styles.tall, { left, width, backgroundColor: color }, grow]} />;
}

const styles = StyleSheet.create({
  spectrum: { position: "absolute", left: WALL.left, top: WALL.spectrumTop, width: SPECTRUM.width, height: SPECTRUM.height },
  bars: { ...StyleSheet.absoluteFillObject, flexDirection: "row", alignItems: "flex-end", gap: SPECTRUM.gap },
  bar: { flex: 1, height: SPECTRUM.rest, borderRadius: SPECTRUM.radius },
  tall: { position: "absolute", top: 0, height: SPECTRUM.height, borderRadius: SPECTRUM.radius, transformOrigin: "50% 100%" },
});
