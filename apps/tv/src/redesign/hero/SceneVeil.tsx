import { memo } from "react";
import { StyleSheet, View } from "react-native";
import LinearGradient from "react-native-linear-gradient";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { alpha } from "../skin/skin";
import { SCENE } from "./sceneLayout";

/**
 * Le voile de la scène (artefact « Mue TV », `.art::after`), dans la couleur de
 * la page : un dégradé depuis la gauche, un autre depuis le bas, où l'image se
 * fond dans la page.
 *
 * Deux calques SEULS, chacun portant son opacité : le voile du titre qui
 * arrive et celui du titre qui part se relaient sans jamais se découvrir
 * ensemble (`relay`) — le bas de l'image s'éclaircirait au milieu du fondu.
 *
 * Dessinés petits puis agrandis par le GPU, comme `SoftGradient` : à la taille
 * de l'écran, le processeur peindrait huit millions de points sur une 4K.
 */
const AnimatedGradient = Animated.createAnimatedComponent(LinearGradient);

const DRAWN = 1 / 8;
const FLAT = 4;

/** Un dégradé qui ne varie que sur un axe, à la taille de la scène. */
function drawing(across: boolean) {
  const width = across ? SCENE.width * DRAWN : FLAT;
  const height = across ? FLAT : Math.round(SCENE.height * DRAWN);
  return {
    style: { position: "absolute" as const, left: (SCENE.width - width) / 2, top: (SCENE.height - height) / 2, width, height },
    scale: [{ scaleX: SCENE.width / width }, { scaleY: SCENE.height / height }],
  };
}

const SIDE = drawing(true);
const FOOT = drawing(false);
const LEFT = { x: 0, y: 0.5 };
const RIGHT = { x: 1, y: 0.5 };
const SIDE_STOPS = [0, 0.3, 0.66];
const FOOT_STOPS = [0.34, 0.48, 0.76, 0.97];

/** Celui qui arrive est plein à mi-course, celui qui part ne pâlit qu'ensuite. */
function relay(value: number): number {
  "worklet";
  return Math.min(1, 2 * value);
}

export const SceneVeil = memo(function SceneVeil({ bg, opacity, leaving, passed }: {
  bg: string;
  opacity: SharedValue<number>;
  /** L'avancée du titre qui arrive, quand celui-ci part. */
  leaving: SharedValue<number> | null;
  passed: SharedValue<number>;
}) {
  const shown = (scale: typeof SIDE.scale) => () => {
    "worklet";
    return { opacity: relay(leaving ? 1 - leaving.value : opacity.value) * (1 - passed.value), transform: scale };
  };
  const side = useAnimatedStyle(shown(SIDE.scale));
  const foot = useAnimatedStyle(shown(FOOT.scale));
  return (
    <View pointerEvents="none" style={styles.clip}>
      <AnimatedGradient colors={[alpha(bg, 0.92), alpha(bg, 0.7), alpha(bg, 0)]} locations={SIDE_STOPS} start={LEFT} end={RIGHT} style={[SIDE.style, side]} />
      <AnimatedGradient colors={[alpha(bg, 0), alpha(bg, 0.2), alpha(bg, 0.82), bg]} locations={FOOT_STOPS} style={[FOOT.style, foot]} />
    </View>
  );
});

const styles = StyleSheet.create({ clip: { ...StyleSheet.absoluteFillObject, overflow: "hidden" } });
