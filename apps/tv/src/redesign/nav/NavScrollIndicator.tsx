import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { railMaxOffset, railThumb, type RailScrollGeometry } from "@tentacle-tv/tv-core";
import { useNavFrame } from "./navFrame";
import { INDICATOR, PAD_X } from "./navGeometry";
import { RAIL_COLORS } from "./navSkin";

/**
 * L'indicateur de position de la liste, discret : une piste fine à droite des
 * entrées, un curseur proportionnel à la part visible. Il paraît avec le
 * panneau : au repos, la barre n'est que des icônes. Absent quand tout tient.
 *
 * Le curseur ne fait que glisser (`translateY`, sur le fil de l'interface) :
 * rien ne se repeint quand la liste défile.
 */
export const NavScrollIndicator = memo(function NavScrollIndicator({ count, geometry, scrollY }: {
  count: number;
  geometry: RailScrollGeometry;
  scrollY: SharedValue<number>;
}) {
  const { itemWidth, openness } = useNavFrame();
  const track = geometry.viewport - INDICATOR.marginY * 2;
  const thumb = railThumb(count, geometry, track);
  const max = railMaxOffset(count, geometry);
  const travel = thumb?.travel ?? 0;
  const move = useAnimatedStyle(
    () => ({ transform: [{ translateY: max > 0 ? travel * Math.min(1, Math.max(0, scrollY.value / max)) : 0 }] }),
    [max, travel],
  );
  const shown = useAnimatedStyle(() => ({ opacity: Math.min(1, openness.value) }));
  if (!thumb) return null;
  return (
    <Animated.View pointerEvents="none" style={[styles.track, { left: PAD_X + itemWidth + INDICATOR.gap, height: track }, shown]}>
      <Animated.View style={[styles.thumb, { height: thumb.size }, move]} />
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  track: {
    position: "absolute",
    top: INDICATOR.marginY,
    width: INDICATOR.width,
    borderRadius: INDICATOR.width / 2,
    backgroundColor: RAIL_COLORS.fill,
  },
  thumb: { width: INDICATOR.width, borderRadius: INDICATOR.width / 2, backgroundColor: RAIL_COLORS.ink3 },
});
