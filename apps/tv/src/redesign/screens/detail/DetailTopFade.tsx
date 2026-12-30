import { memo, useMemo } from "react";
import { StyleSheet } from "react-native";
import Animated, { Extrapolation, interpolate, useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { alpha } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";

/**
 * Le haut de l'écran, PAR-DESSUS la page : une fois qu'on est descendu, ce
 * qui passe au-dessus de la section ancrée s'y efface au lieu d'être coupé
 * net par le bord. Absent en haut de page (l'image y garde son ciel). Il se
 * fond dans la couleur de la page : aucune bande ne se dessine.
 */

/** Plus court que l'ancrage (72) : le titre de la section ancrée reste entier. */
const HEIGHT = 68;

export const DetailTopFade = memo(function DetailTopFade({ scrollY }: { scrollY: SharedValue<number> }) {
  const { bg } = useSkin();
  const shown = useAnimatedStyle(() => ({
    opacity: interpolate(scrollY.value, [120, 360], [0, 1], Extrapolation.CLAMP),
  }));
  const stops = useMemo(() => [alpha(bg, 1), alpha(bg, 0.9), alpha(bg, 0)], [bg]);
  return (
    <Animated.View pointerEvents="none" style={[styles.fade, shown]}>
      <SoftGradient width={STAGE_SIZE.width} height={HEIGHT} colors={stops} locations={[0, 0.45, 1]} />
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  fade: { position: "absolute", top: 0, left: 0, right: 0, height: HEIGHT },
});
