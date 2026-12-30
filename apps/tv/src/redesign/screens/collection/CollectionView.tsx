import { memo, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { AmbientBackdrop } from "../../background/AmbientBackdrop";
import { useAmbientOf, type AmbientSource } from "../../background/ambientSource";
import type { CardModel } from "../../cards/cardTypes";
import type { ArtworkPalette } from "../../color/artworkPalette";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { OpenRowsBody } from "../../openRow/OpenRowsBody";
import { useSkin } from "../../skin/SkinProvider";
import { StatePage } from "../../state/StatePage";
import { EmptyState } from "../library/EmptyState";
import { FilterBar } from "../library/FilterBar";
import { FilterSheetLayer, type FilterSheetLayerProps } from "../library/FilterSheetLayer";
import { GridSkeleton } from "../library/GridSkeleton";
import type { ActiveFilterModel, FilterPillModel, LibraryFilterKey } from "../library/libraryTypes";
import { PageHeading } from "../library/PageHeading";
import { PosterGrid, useGridColumns } from "../library/PosterGrid";
import { StatusPanel, type StatusPanelProps } from "../shared/StatusPanel";

/**
 * Ma liste, Favoris : une page de collection — le nom en très grand
 * (`PageHeading`), ce que c'est et combien de titres dessous, puis TOUTE la
 * collection en rangées. Vide, une page d'état (`StatePage`, la mascotte) dit
 * comment la remplir et offre une sortie (« Parcourir les bibliothèques ») :
 * sans rien de focalisable, la télécommande serait muette.
 *
 * Contrat — tout arrive résolu :
 * - `useWatchlistAll()` (Ma liste, `Filters=Likes`) ou `useFavoritesAll()`
 *   (Favoris, `Filters=IsFavorite`) : `data` → `cards` et `count`,
 *   `isLoading` → `loading`, `isError` → `status` ;
 * - `useCardMarkers` (marqueurs), `paletteFromBlurHash` (lumière) ;
 * - `onEmptyAction` : la navigation vers l'accueil (ou les bibliothèques),
 *   `onPressCard` vers la fiche, `onLongPressCard` vers la feuille
 *   (`useTVCardActions`), le retour de `onFocusCard` vers la lumière du fond.
 * L'entrée du focus (première affiche, sinon l'action du vide) reste à
 * l'intégration (`useTVContentEntry`).
 *
 * Sous le titre, avec des titres seulement, la barre de la bibliothèque
 * réduite au TYPE et au TRI (`pills`, `activeFilters`, CO-3) — mêmes
 * pastilles, mêmes listes en Modal (`FilterSheetLayer`), mêmes clés de
 * focus ; un type sans titre : « Aucun titre ne correspond » (`noResults`,
 * groupe `library:empty`, CO-4).
 */

export interface CollectionEmptyModel {
  title: string;
  message: string;
  actionLabel: string;
}

export interface CollectionViewProps extends FilterSheetLayerProps {
  nav: NavRailProps;
  /** « À regarder », « Vos coups de cœur » : avant le compte, sous le nom. */
  kicker?: string;
  title: string;
  /** « 12 titres ». */
  count?: string;
  cards: CardModel[];
  /** La lumière du fond : l'affiche focalisée, sinon la première. */
  palette: ArtworkPalette;
  /** La lumière de l'affiche focalisée (`ambientSource`) : la vue la suit, l'écran câblé ne se redessine pas. */
  ambient?: AmbientSource;
  /** Colonnes de la grille ; absentes : celles de la taille des cartes réglée (`useCardMetrics`). */
  columns?: number;
  loading?: boolean;
  /** La collection est vide : titre, indice, action. */
  empty?: CollectionEmptyModel | null;
  /** Erreur de chargement : le panneau remplace la grille. */
  status?: StatusPanelProps | null;
  onEmptyAction?: () => void;
  /** La barre (Type, Trier par) ; absente, la page n'en a pas. */
  pills?: FilterPillModel[];
  activeFilters?: ActiveFilterModel[];
  filterLabels?: { activeFilters: string; clearAll: string };
  /** Le type retenu ne garde aucun titre : de quoi l'effacer. */
  noResults?: { title: string; message: string; actionLabel: string } | null;
  onPressPill?: (key: LibraryFilterKey) => void;
  onRemoveFilter?: (id: string) => void;
  onClearAll?: () => void;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onFocusCard?: (card: CardModel) => void;
  /** EN RANGÉES (la carte qui s'ouvre, « Ranger par ») : les rangées, à la place de la grille. */
  rows?: ReactNode;
}

const NO_CARDS: CardModel[] = [];
const NO_ACTIVE: ActiveFilterModel[] = [];

export const CollectionView = memo(function CollectionView(props: CollectionViewProps) {
  const { nav, kicker, title, count, cards, ambient, loading, empty, status, noResults, onEmptyAction, pills, filterLabels } = props;
  const { onPressPill, onRemoveFilter, onClearAll } = props;
  const { bg } = useSkin();
  const activeFilters = props.activeFilters ?? NO_ACTIVE;
  const palette = useAmbientOf(ambient, props.palette);
  const columns = useGridColumns(props.columns);
  // La barre ne vaut qu'avec des titres : ni chargement, ni vide (CO-3).
  const showBar = !loading && !empty;
  const note = [kicker, loading || empty ? undefined : count].filter(Boolean).join(" · ");
  // L'en-tête ne suit pas la lumière : la carte focalisée la change à chaque
  // pas, et un en-tête neuf redessinait la grille entière (cf. `LibraryView`).
  const header = useMemo(
    () => (
      <View style={styles.header}>
        <PageHeading below title={title} note={note || undefined} />
        {showBar && pills && filterLabels ? (
          <FilterBar
            pills={pills}
            active={activeFilters}
            labels={filterLabels}
            onPressPill={onPressPill}
            onRemoveFilter={onRemoveFilter}
            onClearAll={onClearAll}
          />
        ) : null}
      </View>
    ),
    [title, note, showBar, pills, filterLabels, activeFilters, onPressPill, onRemoveFilter, onClearAll],
  );
  const placeholder = loading ? (
    <GridSkeleton columns={columns} rows={2} />
  ) : noResults ? (
    <FocusGroup focusKey="library:empty" style={styles.noResults}>
      <EmptyState
        title={noResults.title}
        message={noResults.message}
        primary={{ label: noResults.actionLabel, icon: "refresh", onPress: onClearAll }}
      />
    </FocusGroup>
  ) : null;
  return (
    <View style={[styles.root, { backgroundColor: bg }]}>
      <AmbientBackdrop palette={palette} />
      {status ? (
        <StatusPanel {...status} />
      ) : empty ? (
        <StatePage title={empty.title} note={empty.message}>
          <PillButton variant="primary" label={empty.actionLabel} focusKey="empty:primary" onPress={onEmptyAction} />
        </StatePage>
      ) : props.rows !== undefined ? (
        <OpenRowsBody header={header} empty={placeholder}>{props.rows}</OpenRowsBody>
      ) : (
        <PosterGrid
          cards={loading ? NO_CARDS : cards}
          columns={columns}
          header={header}
          empty={placeholder}
          onPressCard={props.onPressCard}
          onLongPressCard={props.onLongPressCard}
          onFocusCard={props.onFocusCard}
        />
      )}
      <NavRail {...nav} />
      <FilterSheetLayer
        sheet={props.sheet}
        onSheetClose={props.onSheetClose}
        onSheetExited={props.onSheetExited}
        onSheetOption={props.onSheetOption}
        onSheetClear={props.onSheetClear}
        onSheetApply={props.onSheetApply}
      />
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  // Le nom commence à 84 du haut : la page en laisse 54 (`TV_STAGE.safe.y`).
  header: { gap: 30, paddingTop: 30, marginBottom: 32 },
  noResults: { paddingTop: 20 },
});
