import { memo, useMemo } from "react";
import { StyleSheet } from "react-native";
import Animated, { Extrapolation, interpolate, useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { DETAIL_ANCHOR_TOP } from "@tentacle-tv/tv-core";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { alpha } from "../../skin/skin";

/**
 * Le haut de l'écran, PAR-DESSUS la page : une fois qu'on est descendu, ce qui
 * passe au-dessus du bloc ancré disparaît dans la couleur de la page (`.gone`
 * de l'artefact), sans qu'aucun bloc ne porte d'opacité. Absent en haut de
 * page : l'image y garde son ciel. Il s'arrête avant le bloc ancré.
 */
const HEIGHT = DETAIL_ANCHOR_TOP - 6;

export const DetailTopFade = memo(function DetailTopFade({ scrollY, color }: { scrollY: SharedValue<number>; color: string }) {
  const shown = useAnimatedStyle(() => ({
    opacity: interpolate(scrollY.value, [120, 360], [0, 1], Extrapolation.CLAMP),
  }));
  const stops = useMemo(() => [color, color, alpha(color, 0)], [color]);
  return (
    <Animated.View pointerEvents="none" needsOffscreenAlphaCompositing={false} style={[styles.fade, shown]}>
      <SoftGradient width={STAGE_SIZE.width} height={HEIGHT} colors={stops} locations={[0, 0.72, 1]} />
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  fade: { position: "absolute", top: 0, left: 0, right: 0, height: HEIGHT },
});
