import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FocusAnchor } from "../../focus/FocusAnchor";
import { useOpenCardMetrics } from "../../openRow/OpenCardPage";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { useSkin } from "../../skin/SkinProvider";

/**
 * Un écran qui se charge (le repli de la frontière de chargement de chaque
 * écran paresseux) : la silhouette d'une page — un titre et son texte au pied
 * de la scène, la bande des reprises, une rangée d'affiches — en aplats éteints.
 * Rien ne scintille : aucune animation. La navigation reste (`nav`), pour que
 * rien ne saute quand l'écran arrive ; sans elle, une ancre tient le focus.
 */

export interface ScreenSkeletonProps {
  nav?: NavRailProps;
}

/** Une vignette de la bande des reprises. */
const STILL = { width: 312, height: 176 };

export const ScreenSkeleton = memo(function ScreenSkeleton({ nav }: ScreenSkeletonProps) {
  const skin = useSkin();
  // Les affiches fantômes à la taille des cartes réglée : rien ne saute à l'arrivée.
  const card = useOpenCardMetrics();
  const bone = (key: string | number, width: number, height: number, borderRadius: number, marginTop = 0) => (
    <View key={key} style={[styles.bone, { width, height, borderRadius, borderCurve: "circular", marginTop, backgroundColor: skin.fill }]} />
  );
  return (
    <View style={[styles.root, { backgroundColor: skin.bg }]} accessibilityRole="progressbar">
      <View style={styles.page}>
        {bone("title", 700, 150, 20, 380)}
        {bone("line", 900, 34, 17, 34)}
        {bone("end", 620, 34, 17, 14)}
        <View style={[styles.row, styles.stills]}>{[0, 1, 2, 3, 4].map((i) => bone(i, STILL.width, STILL.height, 20))}</View>
        <View style={[styles.row, styles.posters]}>{[0, 1, 2, 3, 4, 5].map((i) => bone(i, card.posterWidth, card.height, 20))}</View>
      </View>
      {nav ? <NavRail {...nav} /> : <FocusAnchor />}
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1, overflow: "hidden" },
  page: { position: "absolute", left: TV_STAGE.contentLeft, top: 0, right: 0, bottom: 0 },
  row: { flexDirection: "row", gap: 24 },
  stills: { marginTop: 80 },
  posters: { marginTop: 110 },
  bone: { flexShrink: 0 },
});
