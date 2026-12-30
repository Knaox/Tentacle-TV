import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { AmbientBackdrop } from "../../background/AmbientBackdrop";
import { useCardMetrics } from "../../cards/cardSizeMode";
import { NEUTRAL_PALETTE, type ArtworkPalette } from "../../color/artworkPalette";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { colors } from "../../theme/tokens";

/**
 * Un écran qui se charge (le repli de la frontière de chargement de chaque
 * écran paresseux) : la silhouette d'une page — un titre et son texte au pied
 * de la scène, une rangée de vignettes, une d'affiches — en aplats éteints.
 * Rien ne scintille : aucune animation infinie ; la silhouette entre en fondu,
 * et c'est tout. La navigation reste (`nav`), pour que rien ne saute quand
 * l'écran arrive.
 */

export interface ScreenSkeletonProps {
  nav?: NavRailProps;
  palette?: ArtworkPalette;
}

function Bone({ width, height, radius, top = 0 }: { width: number; height: number; radius: number; top?: number }) {
  return <View style={[styles.bone, { width, height, borderRadius: radius, marginTop: top }]} />;
}

export const ScreenSkeleton = memo(function ScreenSkeleton({ nav, palette = NEUTRAL_PALETTE }: ScreenSkeletonProps) {
  // Les rangées fantômes à la taille des cartes réglée : rien ne saute à l'arrivée.
  const { landscape, poster } = useCardMetrics();
  return (
    <View style={styles.root} accessibilityRole="progressbar">
      <AmbientBackdrop palette={palette} />
      <Animated.View entering={FadeIn.duration(400)} style={styles.page}>
        <Bone width={700} height={150} radius={20} top={380} />
        <Bone width={900} height={34} radius={17} top={34} />
        <Bone width={620} height={34} radius={17} top={14} />
        <View style={[styles.row, styles.first]}>
          {[0, 1, 2, 3, 4].map((i) => <Bone key={i} width={landscape.width} height={landscape.height} radius={landscape.radius} />)}
        </View>
        <View style={[styles.row, styles.second]}>
          {[0, 1, 2, 3, 4, 5].map((i) => <Bone key={i} width={poster.width} height={poster.height} radius={poster.radius} />)}
        </View>
      </Animated.View>
      {nav ? <NavRail {...nav} /> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1, overflow: "hidden", backgroundColor: colors.bgTop },
  page: { position: "absolute", left: TV_STAGE.contentLeft, top: 0, right: 0, bottom: 0 },
  row: { flexDirection: "row", gap: TV_STAGE.row.gap },
  first: { marginTop: 80 },
  second: { marginTop: 110 },
  bone: { flexShrink: 0, backgroundColor: colors.fillSoft },
});
