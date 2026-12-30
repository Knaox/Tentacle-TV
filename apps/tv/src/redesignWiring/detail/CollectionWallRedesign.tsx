import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigation } from "@react-navigation/native";
import type { NativeStackNavigationProp } from "@react-navigation/native-stack";
import { useCollectionItems } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { DETAIL_RAIL_KEY, genreEntryKey, pickSort } from "@tentacle-tv/tv-core";
import type { RootStackParamList } from "../../navigation/types";
import { SORT_OPTIONS } from "../../hooks/libraryCatalogParams";
import { useTVCardActions } from "../../components/cards/actions/useTVCardActions";
import { useGenreReprise, useLibraryGroups } from "../../platform/tvos/screens/library";
import { GenreView } from "../../redesign/screens/library/GenreView";
import { GridSettleProvider } from "../../redesign/screens/library/gridSettlePort";
import type { LibraryFilterKey } from "../../redesign/screens/library/libraryTypes";
import type { StatusPanelProps } from "../../redesign/screens/shared/StatusPanel";
import { sortTitles, type GenreSort } from "../browse/useGenreWall";
import { paletteOfItem } from "../cards/cardArtwork";
import { useGridColumnEntries } from "../grid/useGridColumnEntries";
import { useRowCardActions } from "../groups/useRowCardActions";
import { sortLabel } from "../library/libraryFilterModel";
import { sortChoice } from "../library/libraryFilterSheets";
import { useWallCards } from "../library/useColorWall";
import { useFilterSheets } from "../library/useFilterSheets";
import { useWallTold } from "../library/useWallTold";
import { RedesignScreen } from "../screen/RedesignScreen";
import { useRedesignScreen } from "../screen/useRedesignScreen";

/** L'ordre de l'artefact : du premier film au dernier. */
const FIRST_MADE: GenreSort = { sortBy: "ProductionYear", sortOrder: "Ascending" };
const NO_ITEMS: MediaItem[] = [];

/**
 * Une COLLECTION (artefact « Mue TV », page 35) : le mur d'affiches d'un genre,
 * dans l'ordre où ses films sont sortis ; ce que l'on vise s'écrit en haut. La
 * première pastille dit son nom, son nombre de films et ceux déjà vus ; OK y
 * ouvre le volet de la collection elle-même — Ma liste, favori, vu, sa note —,
 * les gestes que la fiche d'avant portait en boutons. « Trier » règle l'ordre.
 *
 * Une page poussée avec la barre, sans entrée allumée, comme une fiche.
 */
export function CollectionWallRedesign({ item }: { item: MediaItem }) {
  const { t } = useTranslation();
  const navigation = useNavigation<NativeStackNavigationProp<RootStackParamList>>();
  const { data, isError, refetch } = useCollectionItems(item.Id);
  const [sort, setSort] = useState<GenreSort>(FIRST_MADE);
  const items = useMemo(() => sortTitles(data ?? NO_ITEMS, sort), [data, sort]);
  const loading = !data && !isError;
  const cards = useWallCards(items);
  const { source, onFocusCard, onSettled } = useWallTold(items);
  const actions = useRowCardActions();
  const { register } = actions;
  useEffect(() => register(items), [register, items]);
  const own = useTVCardActions();
  const { openPoster } = own;
  const openHere = useCallback(() => openPoster(item), [openPoster, item]);

  const goBack = useCallback(() => navigation.goBack(), [navigation]);
  const status: StatusPanelProps | null = isError && !data
    ? { kind: "error", title: t("common:contentErrorTitle"), message: t("common:contentErrorMessage"), primary: { label: t("common:retry"), icon: "refresh", onPress: () => void refetch() } }
    : !loading && items.length === 0
      ? { kind: "empty", title: t("common:noResultsLibrary"), primary: { label: t("common:back"), onPress: goBack } }
      : null;
  const stopped = status !== null;
  const screen = useRedesignScreen({ railKey: DETAIL_RAIL_KEY, entryKey: genreEntryKey({ stopped, items: items.length }) });
  const { focus } = screen;
  useLibraryGroups(focus);
  const settled = useGridColumnEntries(focus, items.length);
  useGenreReprise(focus, { stopped, items: items.length });

  const model = useMemo(
    () => ({
      choiceOf: (key: LibraryFilterKey, state: GenreSort) => (key === "sort" ? sortChoice(t, state) : null),
      apply: (state: GenreSort, _key: LibraryFilterKey, id: string) => {
        const option = SORT_OPTIONS.find((candidate) => candidate.value === id);
        return option ? pickSort(state, option) : state;
      },
    }),
    [t],
  );
  const sheets = useFilterSheets(sort, setSort, focus, model);
  const { openSheet } = sheets;
  const openSort = useCallback(() => openSheet("sort"), [openSheet]);

  const here = useMemo(() => ({ label: item.Name ?? "", count: data ? countOf(data, t) : undefined }), [item.Name, data, t]);
  const made = sort.sortBy === FIRST_MADE.sortBy && sort.sortOrder === FIRST_MADE.sortOrder;
  const pill = useMemo(() => ({ label: t("library:sort"), value: made ? t("tvDetail:sortYear") : sortLabel(t, sort) }), [t, made, sort]);
  const first = data?.[0];
  const palette = useMemo(() => paletteOfItem(item) ?? (first ? paletteOfItem(first) : null), [item, first]);
  const wall = useMemo(
    () => ({ told: source, cards, loading, onFocusCard, onSettled, onPressCard: actions.onPressCard, onLongPressCard: actions.onLongPressCard }),
    [source, cards, loading, onFocusCard, onSettled, actions.onPressCard, actions.onLongPressCard],
  );
  return (
    <RedesignScreen screen={screen}>
      <GridSettleProvider value={settled}>
        <GenreView
          nav={screen.nav}
          here={here}
          sort={pill}
          palette={palette}
          wall={wall}
          status={status}
          onOpenHere={openHere}
          onOpenSort={openSort}
          sheet={sheets.sheet}
          onSheetOption={sheets.onSheetOption}
          onSheetClose={sheets.closeSheet}
          onSheetExited={sheets.onSheetExited}
        />
      </GridSettleProvider>
      {actions.sheet}
      {own.sheet}
    </RedesignScreen>
  );
}

/** « 8 films, 2 vus » ; « 8 titres » dès qu'une série s'y trouve. */
function countOf(items: readonly MediaItem[], t: (key: string, options?: Record<string, unknown>) => string): string {
  const films = items.every((entry) => entry.Type === "Movie");
  const watched = items.filter((entry) => entry.UserData?.Played).length;
  return [t(films ? "media:sagaFilms" : "library:titles", { count: items.length }), ...(watched > 0 ? [t("media:sagaWatched", { count: watched })] : [])].join(", ");
}
