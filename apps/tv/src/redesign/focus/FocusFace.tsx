import { memo, type ReactNode } from "react";
import { View, type StyleProp, type ViewStyle } from "react-native";
import { TV_MOTION } from "@tentacle-tv/theme";
import { useMotionMs } from "../motion/nativeMotion";
import { FOCUS_WHITE } from "../skin/skin";
import { FOCUS_FRAME } from "./FocusFrame";
import { NativeFocusFace } from "./nativeRing";

/**
 * L'IMAGE d'une carte et son cadre blanc, d'une seule vue (Android TV,
 * `nativeRing`) : son fond, son arrondi, ce qu'elle porte, et le cadre
 * (`FOCUS_FRAME` : 5 points, à 5 points) que le natif trace dès que sa cible a le
 * focus. OK enfoncé, elle s'enfonce d'un cran, son cadre avec elle.
 *
 * À poser dans une cible (`FocusTarget`), en premier enfant : l'appui ne lui
 * arrive que de là ; le focus, lui, la trouve à n'importe quelle profondeur.
 */
export const FocusFace = memo(function FocusFace({ nativeID, width, height, radius, ringRadius = radius, color, style, children }: {
  nativeID?: string;
  width: number;
  height: number;
  radius: number;
  /** L'arrondi que le cadre suit, si la vue n'a pas le sien : une image aux coins peints (`CornerCover`). */
  ringRadius?: number;
  /** Derrière l'image ; sans : rien. */
  color?: string;
  style?: StyleProp<ViewStyle>;
  children: ReactNode;
}) {
  const pressMs = useMotionMs(TV_MOTION.press.inMs);
  const Face = NativeFocusFace ?? View;
  return (
    <Face
      nativeID={nativeID}
      collapsable={false}
      style={[{ width, height, borderRadius: radius, backgroundColor: color }, style]}
      ringRadius={ringRadius}
      ringWidth={FOCUS_FRAME.width}
      ringGap={FOCUS_FRAME.gap}
      ringColor={FOCUS_WHITE}
      pressedScale={TV_MOTION.press.scale}
      pressMs={pressMs}
    >
      {children}
    </Face>
  );
});
