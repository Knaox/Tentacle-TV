import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { AmbientBackdrop } from "../../background/AmbientBackdrop";
import { NEUTRAL_PALETTE, type ArtworkPalette } from "../../color/artworkPalette";
import { Chip } from "../../controls/Chip";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { skinOfPalette } from "../../skin/artworkSkin";
import { skinColors } from "../../skin/skin";
import { SkinProvider } from "../../skin/SkinProvider";
import { StatusPanel, type StatusPanelProps } from "../shared/StatusPanel";
import { FilterSheetLayer, type FilterSheetLayerProps } from "./FilterSheetLayer";
import { PosterWall, type PosterWallProps } from "./PosterWall";

/**
 * Parcourir un genre ou un studio (artefact « Mue TV », `parcourir`) : le même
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
  onOpenSort?: () => void;
}

const TOOLS_REVEAL: FocusSectionReveal = { mode: "start" };

export const GenreView = memo(function GenreView({ nav, here, sort, palette, wall, status, onOpenSort, ...sheets }: GenreViewProps) {
  const skin = skinOfPalette(palette);
  return (
    <SkinProvider skin={skin}>
      <View style={[styles.root, { backgroundColor: skinColors(skin).bg }]}>
        <AmbientBackdrop palette={palette ?? NEUTRAL_PALETTE} />
        {status ? (
          <StatusPanel {...status} />
        ) : (
          <PosterWall
            {...wall}
            tools={
              <FocusGroup focusKey="filters">
                <FocusSection focusKey="filters:pills" reveal={TOOLS_REVEAL} style={styles.tools}>
                  <Chip label={here.label} detail={here.count} selected focusKey="pill:here" />
                  <Chip icon="sort" label={sort.label} detail={sort.value} focusKey="pill:sort" onPress={onOpenSort} />
                </FocusSection>
              </FocusGroup>
            }
          />
        )}
        <NavRail {...nav} />
        <FilterSheetLayer {...sheets} />
      </View>
    </SkinProvider>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  tools: { flexDirection: "row", gap: 16 },
});
