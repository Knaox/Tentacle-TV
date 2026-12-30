import { memo, useLayoutEffect, useRef, type ReactNode } from "react";
import { StyleSheet, Text } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue, withDelay } from "react-native-reanimated";
import { MetaLine } from "../../hero/MetaLine";
import { MOTION_ENABLED, motionTo } from "../../motion/motion";
import { FOCUS_SCALES } from "../../render/focusScale";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { WALL } from "./wallLayout";
import { useWallTold, type WallToldSource } from "./wallTold";

/**
 * Ce que l'on vise se lit en haut, toujours au même endroit (artefact « Mue
 * TV », `tell`) : le titre, sa ligne d'infos, une ligne de son résumé. Les
 * affiches, elles, n'ont pas de légende.
 *
 * Seul ce composant se redessine à un pas du focus. Sur Apple TV, les trois
 * lignes montent de 12 points l'une après l'autre ; ailleurs, elles se
 * remplacent.
 */
export const WallTell = memo(function WallTell({ source }: { source: WallToldSource }) {
  const told = useWallTold(source);
  const { ink, ink2 } = useSkin();
  if (!told) return null;
  return (
    <Animated.View style={styles.tell} pointerEvents="none">
      <Line of={told.id} rank={0} style={styles.title}>
        <Text style={[text.d1, { color: ink }]} numberOfLines={1}>{told.title}</Text>
      </Line>
      <Line of={told.id} rank={1} style={styles.meta}>
        <MetaLine items={told.meta} singleLine />
      </Line>
      <Line of={told.id} rank={2}>
        <Text style={[text.body, { color: ink2 }]} numberOfLines={1}>{told.overview ?? " "}</Text>
      </Line>
    </Animated.View>
  );
});

const RISE = 12;
const STEP_MS = 24;
/** Le contenu qui monte n'est joué que là où l'artefact le joue : sur Apple TV. */
const RISES = MOTION_ENABLED && FOCUS_SCALES;

function Line({ of, rank, style, children }: { of: string; rank: number; style?: object; children: ReactNode }) {
  const reduced = useReducedMotion();
  const p = useSharedValue(1);
  const shown = useRef(of);
  useLayoutEffect(() => {
    if (shown.current === of) return;
    shown.current = of;
    if (!RISES || reduced) return;
    p.value = 0;
    p.value = withDelay(rank * STEP_MS, motionTo(1, "page"));
  }, [of, rank, reduced, p]);
  const rise = useAnimatedStyle(() => ({ opacity: p.value, transform: [{ translateY: RISE * (1 - p.value) }] }));
  return <Animated.View style={[style, rise]}>{children}</Animated.View>;
}

const styles = StyleSheet.create({
  tell: { position: "absolute", left: WALL.left, right: WALL.right, top: WALL.tellTop },
  title: { paddingBottom: 6 },
  // Sa hauteur ne dépend pas de ce qu'elle porte : la ligne du résumé ne bouge jamais.
  meta: { height: 40, marginTop: 12, marginBottom: 10, justifyContent: "center" },
});
