import { memo } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { FOCUS_WHITE } from "../skin/skin";
import { useFocusProgress } from "./useFocusProgress";

/**
 * LE CADRE DU FOCUS autour d'une image (et de la pilule de lecture) : blanc,
 * 5 points, à 5 points du bord. À poser en DERNIER enfant de la vue qui a la
 * taille de l'image, sans `overflow: "hidden"` : il en déborde de 10 points.
 *
 * `focused` : le cadre tient son propre fondu ; `progress` : il suit une valeur
 * partagée déjà là (l'agrandissement d'une carte), sans animation de plus.
 */
export const FOCUS_FRAME = { width: 5, gap: 5 } as const;
/** Ce que le cadre déborde de l'image, de chaque côté. */
export const FOCUS_FRAME_OUTSET = FOCUS_FRAME.width + FOCUS_FRAME.gap;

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
  const fade = useAnimatedStyle(() => ({ opacity: Math.min(1, p.value) }));
  return <Animated.View pointerEvents="none" style={[styles.frame, { borderRadius: radius + FOCUS_FRAME_OUTSET }, style, fade]} />;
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
  },
});
