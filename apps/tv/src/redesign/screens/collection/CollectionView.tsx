import { memo, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { EVENING_KEY } from "@tentacle-tv/tv-core";
import { AmbientBackdrop } from "../../background/AmbientBackdrop";
import { NEUTRAL_PALETTE, type ArtworkPalette } from "../../color/artworkPalette";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { OpenRowsBody } from "../../openRow/OpenRowsBody";
import { skinOfPalette } from "../../skin/artworkSkin";
import { skinColors } from "../../skin/skin";
import { SkinProvider } from "../../skin/SkinProvider";
import { StatePage } from "../../state/StatePage";
import { FilterSheetLayer, type FilterSheetLayerProps } from "../library/FilterSheetLayer";
import { PageHeading } from "../library/PageHeading";
import { RowsSkeleton } from "../library/RowsSkeleton";
import { StatusPanel, type StatusPanelProps } from "../shared/StatusPanel";

/**
 * Ma liste et Mes favoris (artefact « Mue TV », `listp` et `favoris`) : le nom
 * en très grand, une phrase dessous, puis toute la liste en rangées.
 *
 * Ma liste a deux boutons : « Lancer la soirée » — ses titres se lisent à la
 * suite, l'entrée de la page — et « Ranger par ». Mes favoris n'en a pas. Ma
 * liste porte les couleurs du titre qu'elle lirait d'abord (`palette`) ; la
 * barre et le volet restent à Tentacle.
 *
 * Vide, une page d'état (`StatePage`, la mascotte) dit comment la remplir, et
 * offre deux sorties : l'accueil, la recherche.
 *
 * Clés de focus : `pill:evening`, `pill:group` (groupe `filters`, section
 * `filters:pills`, comme une bibliothèque) ; `empty:primary`,
 * `empty:secondary`. Contrat : `redesignWiring/collection/CollectionRedesign`.
 */
export interface CollectionViewProps extends FilterSheetLayerProps {
  nav: NavRailProps;
  title: string;
  /** « 7 titres, 7 h 26. « Lancer la soirée » les lit à la suite. », ou « 4 titres ». */
  note: string;
  /** Les couleurs de la page ; absentes : celles de Tentacle. */
  palette?: ArtworkPalette | null;
  /** Les deux boutons de Ma liste ; absents : Mes favoris. */
  tools?: { evening: string; group: string; groupValue: string } | null;
  rows: ReactNode;
  loading?: boolean;
  empty?: { title: string; message: string; explore: string; find: string } | null;
  /** Erreur de chargement : le panneau remplace la page. */
  status?: StatusPanelProps | null;
  onStartEvening?: () => void;
  onOpenGroup?: () => void;
  onExplore?: () => void;
  onFind?: () => void;
}

const TOOLS_REVEAL: FocusSectionReveal = { mode: "start" };

export const CollectionView = memo(function CollectionView({ nav, title, note, palette, tools, rows, loading = false, empty, status, onStartEvening, onOpenGroup, onExplore, onFind, ...sheets }: CollectionViewProps) {
  const skin = skinOfPalette(palette);
  // Stable : un en-tête neuf redessinait la page entière.
  const header = useMemo(
    () => (
      <View style={styles.header}>
        <PageHeading title={title} below={note} />
        {tools ? (
          <FocusGroup focusKey="filters">
            <FocusSection focusKey="filters:pills" reveal={TOOLS_REVEAL} style={styles.tools}>
              <PillButton variant="brand" icon="play" label={tools.evening} focusKey={EVENING_KEY} onPress={onStartEvening} />
              <PillButton icon="layers" label={tools.group} detail={tools.groupValue} focusKey="pill:group" onPress={onOpenGroup} />
            </FocusSection>
          </FocusGroup>
        ) : null}
      </View>
    ),
    [title, note, tools, onStartEvening, onOpenGroup],
  );
  return (
    <SkinProvider skin={skin}>
      <View style={[styles.root, { backgroundColor: skinColors(skin).bg }]}>
        <AmbientBackdrop palette={palette ?? NEUTRAL_PALETTE} />
        {status ? (
          <StatusPanel {...status} />
        ) : empty ? (
          <StatePage title={empty.title} note={empty.message}>
            <PillButton label={empty.explore} focusKey="empty:primary" onPress={onExplore} />
            <PillButton icon="search" label={empty.find} focusKey="empty:secondary" onPress={onFind} />
          </StatePage>
        ) : (
          <OpenRowsBody header={header} empty={loading ? <RowsSkeleton /> : null}>{rows}</OpenRowsBody>
        )}
        <NavRail {...nav} />
        <FilterSheetLayer {...sheets} />
      </View>
    </SkinProvider>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  // Le nom commence à 84 du haut (la page en laisse 54, `TV_STAGE.safe.y`) ; la première rangée, à 58 de ce qui la précède.
  header: { gap: 30, paddingTop: 30, marginBottom: 46 },
  tools: { flexDirection: "row", gap: 16 },
});
