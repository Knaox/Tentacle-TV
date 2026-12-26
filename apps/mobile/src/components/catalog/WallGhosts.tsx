/**
 * LES EMPLACEMENTS d'un mur, sous les affiches : un saut au ruban, un élan très long, et la place de chaque titre est déjà
 * là, dans la couleur que le ruban lui connaît. Un écran d'emplacements seulement, qui tournent : chaque rangée sortie d'un
 * côté rentre de l'autre. Tout se décide sur le fil d'interface, sans attendre React ni une image.
 */
import { memo, useEffect } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useDerivedValue, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useKitSize, useSkin, type GridLayout } from "@/kit";
import { ghostRow } from "./wallKeys";

interface WallGhostsProps {
  grid: GridLayout;
  /** La hauteur d'une rangée, son écart compris. */
  row: number;
  /** Les titres du mur. */
  total: number;
  scrollY: SharedValue<number>;
  /** Où commence le mur dans la page. */
  top: SharedValue<number>;
  /** La couleur de chaque titre, dans l'ordre du mur ; absente : un gris de la page. */
  tints?: readonly (string | undefined)[];
}

export const WallGhosts = memo(function WallGhosts({ grid, row, total, scrollY, top, tints }: WallGhostsProps) {
  const { height } = useKitSize();
  const pool = Math.min(Math.ceil(total / grid.columns), Math.ceil(height / row) + 2);
  const colors = useSharedValue<readonly (string | undefined)[]>(tints ?? []);
  useEffect(() => { colors.value = tints ?? []; }, [colors, tints]);
  const first = useDerivedValue(() => Math.max(0, Math.floor((scrollY.value - top.value) / row)), [row]);
  return (
    <View pointerEvents="none" accessible={false} importantForAccessibility="no-hide-descendants" accessibilityElementsHidden style={StyleSheet.absoluteFill}>
      {Array.from({ length: pool }, (_, at) => <GhostRow key={at} at={at} pool={pool} grid={grid} row={row} total={total} first={first} colors={colors} />)}
    </View>
  );
});

interface GhostRowProps {
  at: number;
  pool: number;
  grid: GridLayout;
  row: number;
  total: number;
  first: SharedValue<number>;
  colors: SharedValue<readonly (string | undefined)[]>;
}

function GhostRow({ at, pool, grid, row, total, first, colors }: GhostRowProps) {
  const rank = useDerivedValue(() => ghostRow(at, first.value, pool), [at, pool]);
  const place = useAnimatedStyle(() => ({ transform: [{ translateY: rank.value * row }] }), [row]);
  return (
    <Animated.View style={[st.row, place]}>
      {Array.from({ length: grid.columns }, (_, column) => (
        <Ghost key={column} column={column} grid={grid} total={total} rank={rank} colors={colors} />
      ))}
    </Animated.View>
  );
}

function Ghost({ column, grid, total, rank, colors }: { column: number; grid: GridLayout; total: number; rank: SharedValue<number>; colors: GhostRowProps["colors"] }) {
  const { styles } = useSkin();
  const { columns, cell, gap } = grid;
  const here = useAnimatedStyle(() => ({ opacity: rank.value * columns + column < total ? 1 : 0 }), [columns, column, total]);
  const tint = useAnimatedStyle(() => ({ backgroundColor: colors.value[rank.value * columns + column] ?? "transparent" }), [columns, column]);
  return (
    <Animated.View style={[st.ghost, { left: column * (cell + gap) + EDGE, width: cell - EDGE * 2, height: cell * 1.5 - EDGE * 2 }, styles.fill.fill2, here]}>
      <Animated.View style={[StyleSheet.absoluteFill, tint]} />
    </Animated.View>
  );
}

/** Un cheveu en retrait : sous une affiche, l'emplacement ne dépasse pas. */
const EDGE = 1;

const st = StyleSheet.create({
  row: { position: "absolute", left: 0, right: 0, top: EDGE },
  ghost: { position: "absolute", top: 0, borderRadius: 11, overflow: "hidden", borderCurve: "continuous" },
});
