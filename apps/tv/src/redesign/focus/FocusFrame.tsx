import { memo } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedReaction, useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { FOCUS_WHITE } from "../skin/skin";
import { useFocusProgress } from "./useFocusProgress";

/**
 * LE CADRE DU FOCUS autour d'une image (et de la pilule de lecture) : blanc,
 * 5 points, à 5 points du bord. À poser en DERNIER enfant de la vue qui a la
 * taille de l'image, sans `overflow: "hidden"` : il en déborde de 10 points.
 *
 * Il paraît d'un coup dès que le focus arrive, et part d'un coup dès qu'il s'en
 * va : c'est l'image qui bouge, jamais lui (un `outline` sans transition dans
 * l'artefact). `focused` : il tient sa propre valeur ; `progress` : il lit le
 * sens d'une valeur partagée déjà là (l'agrandissement d'une carte).
 */
export const FOCUS_FRAME = { width: 5, gap: 5 } as const;
/** Ce que le cadre déborde de l'image, de chaque côté. */
export const FOCUS_FRAME_OUTSET = FOCUS_FRAME.width + FOCUS_FRAME.gap;

/** Au-dessus : le focus est arrivé. */
const NEAR = 0.95;

export interface FocusFrameProps {
  /** L'arrondi de l'image ; celui du cadre s'en déduit. */
  radius: number;
  focused?: boolean;
  progress?: SharedValue<number>;
  style?: StyleProp<ViewStyle>;
}

export const FocusFrame = memo(function FocusFrame({ radius, focused = false, progress, style }: FocusFrameProps) {
  const own = useFocusProgress(progress === undefined && focused);
  const p = progress ?? own;
  const lit = useSharedValue(0);
  useAnimatedReaction(
    () => p.value,
    (now, before) => {
      // Posé, le ressort rebondit autour de 1 : là, il reste. Rentré, il frôle 0 : là, il ne revient pas.
      if (now > NEAR || (before !== null && now > before && now > 1 - NEAR)) lit.value = 1;
      else if (before === null || now < before) lit.value = 0;
    },
    [p],
  );
  const shown = useAnimatedStyle(() => ({ opacity: lit.value }));
  return <Animated.View pointerEvents="none" style={[styles.frame, { borderRadius: radius + FOCUS_FRAME_OUTSET }, style, shown]} />;
});

const styles = StyleSheet.create({
  frame: {
    ...StyleSheet.absoluteFillObject,
    top: -FOCUS_FRAME_OUTSET,
    left: -FOCUS_FRAME_OUTSET,
    right: -FOCUS_FRAME_OUTSET,
    bottom: -FOCUS_FRAME_OUTSET,
    borderWidth: FOCUS_FRAME.width,
    borderColor: FOCUS_WHITE,
    // Sans enfant, rien à rogner : le système trace alors le liseré lui-même, net à toute échelle. Sinon, React Native
    // le peint dans une petite image étirée, et ses coins font des marches en 4K.
    overflow: "hidden",
    borderCurve: "circular",
  },
});
