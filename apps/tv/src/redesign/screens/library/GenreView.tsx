import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { NEUTRAL_PALETTE, type ArtworkPalette } from "../../color/artworkPalette";
import { Chip } from "../../controls/Chip";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { skinOfPalette } from "../../skin/artworkSkin";
import { SkinProvider } from "../../skin/SkinProvider";
import { StatusPanel, type StatusPanelProps } from "../shared/StatusPanel";
import { FilterSheetLayer, type FilterSheetLayerProps } from "./FilterSheetLayer";
import { Ground } from "./Ground";
import { PosterWall, type PosterWallProps } from "./PosterWall";

/**
 * Parcourir un genre, un studio ou une collection (artefact « Mue TV », `parcourir`, `collection`) : le même
 * mur que la bibliothèque rangée par couleur, sans spectre. En tête, ce que
 * l'on parcourt et son nombre de titres, puis « Trier ». La page porte les
 * couleurs de son premier titre.
 *
 * Clés de focus : `pill:here` (ce que l'on parcourt : OK n'y fait rien, il se
 * lit) et `pill:sort`, dans le groupe `filters`, comme une bibliothèque ;
 * `grid:<index>`.
 */
export interface GenreViewProps extends FilterSheetLayerProps {
  nav: NavRailProps;
  /** « Animation », « 16 titres ». */
  here: { label: string; count?: string };
  sort: { label: string; value: string };
  palette?: ArtworkPalette | null;
  wall: Omit<PosterWallProps, "tools" | "spectrum">;
  status?: StatusPanelProps | null;
  /** OK sur ce que l'on parcourt : le volet d'une collection ; un genre n'en a pas. */
  onOpenHere?: () => void;
  onOpenSort?: () => void;
}

const TOOLS_REVEAL: FocusSectionReveal = { mode: "start" };

export const GenreView = memo(function GenreView({ nav, here, sort, palette, wall, status, onOpenHere, onOpenSort, ...sheets }: GenreViewProps) {
  const tools = useMemo(
    () => (
      <FocusGroup focusKey="filters">
        <FocusSection focusKey="filters:pills" reveal={TOOLS_REVEAL} style={styles.tools}>
          <Chip label={here.label} detail={here.count} selected focusKey="pill:here" onPress={onOpenHere} />
          <Chip icon="sort" label={sort.label} detail={sort.value} focusKey="pill:sort" onPress={onOpenSort} />
        </FocusSection>
      </FocusGroup>
    ),
    [here.label, here.count, sort.label, sort.value, onOpenHere, onOpenSort],
  );
  return (
    <View style={styles.root}>
      <SkinProvider skin={skinOfPalette(palette)}>
        <Ground palette={palette ?? NEUTRAL_PALETTE} />
        {status ? <StatusPanel {...status} /> : <PosterWall {...wall} tools={tools} />}
      </SkinProvider>
      <NavRail {...nav} />
      <FilterSheetLayer {...sheets} />
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  tools: { flexDirection: "row", gap: 16 },
});
