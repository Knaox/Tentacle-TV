import { memo, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { NEUTRAL_PALETTE } from "../../color/artworkPalette";
import { FocusGroup } from "../../focus/FocusGroup";
import { PageBody } from "../../motion/PageBody";
import { Rise, RiseGroup } from "../../motion/rise";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { OpenRowsBody } from "../../openRow/OpenRowsBody";
import { StatusPanel, type StatusPanelProps } from "../shared/StatusPanel";
import { EmptyState } from "./EmptyState";
import { FilterBar } from "./FilterBar";
import { FilterSheetLayer, type FilterSheetLayerProps } from "./FilterSheetLayer";
import { Ground } from "./Ground";
import type { FilterPillModel, LibraryFilterKey } from "./libraryTypes";
import { PageHeading } from "./PageHeading";
import { PosterWall, type PosterWallProps } from "./PosterWall";
import { RowsSkeleton } from "./RowsSkeleton";

/**
 * Une bibliothèque (artefact « Mue TV », `library` et `films-couleur`). Deux
 * dispositions, les mêmes quatre pastilles :
 * - EN RANGÉES : son nom en très grand, ses nombres à côté (« 19 titres »,
 *   « 20 h 18 en tout »), les pastilles, puis une rangée par groupe ;
 * - PAR COULEUR (`wall`) : le mur (`PosterWall`), sans son nom — ce que l'on
 *   vise prend sa place.
 *
 * Contrat — tout arrive résolu (`redesignWiring/library/LibraryRedesign`) :
 * l'état des filtres mis en mots (`pills`, `sheet`), les rangées déjà montées
 * (`rows`), le mur (`wall`). Retour et focus restent à l'intégration. Le fond
 * reste à Tentacle : un pas du focus ne redessine pas la page.
 */
export interface LibraryViewProps extends FilterSheetLayerProps {
  nav: NavRailProps;
  title: string;
  /** Les nombres, à côté du nom. */
  facts: readonly string[];
  pills: FilterPillModel[];
  loading?: boolean;
  /** Filtres trop serrés : aucun titre, et de quoi les desserrer. */
  noResults?: { title: string; message: string; actionLabel: string } | null;
  /** Bibliothèque vide ou erreur : le panneau remplace la page. */
  status?: StatusPanelProps | null;
  rows?: ReactNode;
  /** Rangée par couleur : le mur, à la place des rangées. */
  wall?: Omit<PosterWallProps, "tools" | "loading" | "empty"> | null;
  onPressPill?: (key: LibraryFilterKey) => void;
  /** « Tout effacer » depuis le vide des filtres trop serrés. */
  onClearAll?: () => void;
}

/** Les rangées montent après les deux morceaux de l'en-tête (60, puis 42 de l'un à l'autre). */
export const ROWS_DELAY_MS = 60 + 2 * 42;

export const LibraryView = memo(function LibraryView({ nav, title, facts, pills, loading = false, noResults, status, rows, wall, onPressPill, onClearAll, ...sheets }: LibraryViewProps) {
  // Des éléments stables : neufs à chaque rendu, ils redessinaient toute la page.
  const bar = useMemo(() => <FilterBar pills={pills} onPressPill={onPressPill} />, [pills, onPressPill]);
  const header = useMemo(
    () => (
      <RiseGroup>
        <Rise index={0}><PageHeading title={title} facts={facts} /></Rise>
        <Rise index={1} style={styles.tools}>{bar}</Rise>
      </RiseGroup>
    ),
    [title, facts, bar],
  );
  const empty = useMemo(
    () => (noResults ? <EmptyState title={noResults.title} message={noResults.message} action={{ label: noResults.actionLabel, icon: "refresh", onPress: onClearAll }} /> : null),
    [noResults, onClearAll],
  );
  const instead = useMemo(
    () => (loading ? <RowsSkeleton /> : empty ? <FocusGroup focusKey="library:empty">{empty}</FocusGroup> : null),
    [loading, empty],
  );
  return (
    <View style={styles.root}>
      <Ground palette={NEUTRAL_PALETTE} />
      {status ? (
        <StatusPanel {...status} />
      ) : wall ? (
        <PosterWall {...wall} tools={bar} loading={loading} empty={empty} />
      ) : (
        <PageBody pushed={nav.expanded}>
          <OpenRowsBody header={header} empty={instead}><RiseGroup delayMs={ROWS_DELAY_MS}>{rows}</RiseGroup></OpenRowsBody>
        </PageBody>
      )}
      <NavRail {...nav} />
      <FilterSheetLayer {...sheets} />
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  // La première rangée, à 44 des pastilles (`OpenRowsBody` en laisse 12).
  tools: { marginTop: 34, marginBottom: 32 },
});
