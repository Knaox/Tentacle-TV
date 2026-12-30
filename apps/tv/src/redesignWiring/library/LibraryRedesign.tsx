import { useCallback, useEffect, useMemo, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useGenres, useLibraries, useLibraryFacts } from "@tentacle-tv/api-client";
import { GRID_FIRST_KEY, LIBRARY_LOADING_ENTRY, filterPillPress, libraryEntryKey, tvDuration } from "@tentacle-tv/tv-core";
import { useLibraryFilters } from "../../hooks/useLibraryFilters";
import { railNavigate } from "../../navigation/railNavigate";
import type { RootStackParamList } from "../../navigation/types";
import { usePerfReady } from "../../platform/perf";
import { useClearAllFocus, useLibraryGroups, useLibraryLoadReprise, useWallReprise } from "../../platform/tvos/screens/library";
import { RENDER } from "../../redesign/render/renderProfile";
import { GridSettleProvider } from "../../redesign/screens/library/gridSettlePort";
import type { LibraryFilterKey } from "../../redesign/screens/library/libraryTypes";
import { LibraryView } from "../../redesign/screens/library/LibraryView";
import type { StatusPanelProps } from "../../redesign/screens/shared/StatusPanel";
import { useGridColumnEntries } from "../grid/useGridColumnEntries";
import { LibraryGroupRows, groupRowKey } from "../groups/LibraryGroupRows";
import { useLibraryRowGroups } from "../groups/useLibraryRowGroups";
import { useRowCardActions } from "../groups/useRowCardActions";
import { RedesignScreen } from "../screen/RedesignScreen";
import { useHeldWhile } from "../screen/useHeldWhile";
import { useRedesignScreen } from "../screen/useRedesignScreen";
import { filterMenuOf, pillsOf, type GenreOption } from "./libraryFilterModel";
import { applyOption, choiceOf, clearFilters, toggleCriterion } from "./libraryFilterSheets";
import { useColorWall } from "./useColorWall";
import { useFilterSheets } from "./useFilterSheets";
import { useRandomTitle } from "./useRandomTitle";

type Params = RootStackParamList["Library"];

/** Android TV : la page sous un volet ne suit pas chaque choix (profil
 *  `holdUnderPanels`) ; l'Apple TV la redessine comme avant. */
const HOLD_UNDER_SHEET = RENDER.holdUnderPanels;

const goHome = () => railNavigate("Home");
const NO_GENRES: GenreOption[] = [];

/**
 * Une bibliothèque (artefact « Mue TV », `library` et `films-couleur`) : son nom,
 * ses titres et sa durée, quatre pastilles, puis une rangée par groupe
 * (`LibraryGroupRows`, tv-core `groups/libraryGroups.ts`) — ou, rangée par
 * couleur, un seul mur (`useColorWall`). Tous les filtres sont dans le volet
 * « Filtrer » ; ils s'appliquent dans chaque rangée et sur le mur, retenus pour
 * la session (`useLibraryFilters`).
 *
 * L'arrivée vise la première carte ; pendant un premier chargement, la pastille
 * de tête tient le focus, et la première carte le reprend à son arrivée si
 * personne n'a bougé entre-temps (tv-core `focus/libraryFocus.ts`).
 */
export function LibraryRedesign({ libraryId, libraryName }: Params) {
  const { t } = useTranslation();
  const { filters, update, hasActiveFilters } = useLibraryFilters(libraryId);
  const { data: genreList } = useGenres(libraryId);
  const { data: libraries } = useLibraries();
  const genreOptions = useMemo<GenreOption[] | undefined>(() => genreList?.map((g) => ({ id: g.Id, name: g.Name })), [genreList]);
  const genres = genreOptions ?? NO_GENRES;
  const title = libraries?.find((library) => library.Id === libraryId)?.Name ?? libraryName;
  const rows = useLibraryRowGroups(libraryId, filters, genreOptions);
  const { mode, groups } = rows;
  const rainbow = mode === "color";
  const wall = useColorWall(libraryId, filters, rainbow);
  const actions = useRowCardActions();
  const { register } = actions;
  useEffect(() => register(wall.items), [register, wall.items]);

  const failed = rainbow ? wall.failed : rows.failed;
  const loading = !failed && (rainbow ? wall.loading : groups === null);
  const shown = rainbow ? wall.items.length : groups?.length ?? 0;
  // Une plateforme se filtre ici : le mur sait seul combien il en garde.
  const total = rainbow && !loading ? wall.items.length : rows.total;
  const nothing = !loading && shown === 0;
  const status: StatusPanelProps | null = failed
    ? {
        kind: "error",
        title: t("common:contentErrorTitle"),
        message: t("common:contentErrorMessage"),
        primary: { label: t("common:retry"), icon: "refresh", onPress: rainbow ? wall.retry : rows.retry },
        secondary: { label: t("common:backHome"), icon: "home", onPress: goHome },
      }
    : nothing && !hasActiveFilters
      ? { kind: "empty", title: t("library:emptyTitle"), message: t("library:emptyHint"), primary: { label: t("common:backHome"), icon: "home", onPress: goHome } }
      : null;
  const stopped = status !== null;
  const noResults = useMemo(
    () => (!stopped && nothing ? { title: t("library:emptyFilteredTitle"), message: t("library:emptyFilteredHint"), actionLabel: t("library:clearAll") } : null),
    [stopped, nothing, t],
  );

  const first = !rainbow && groups?.[0] ? `${groupRowKey(groups[0])}:0` : GRID_FIRST_KEY;
  const screen = useRedesignScreen({
    railKey: `Library_${libraryId}`,
    entryKey: libraryEntryKey({ status: stopped, loading, items: shown, noResults: noResults !== null }, first),
    rewindRows: true,
  });
  const { focus } = screen;
  useLibraryGroups(focus);
  const wallSettled = useGridColumnEntries(focus, rainbow ? wall.items.length : 0);

  // Sa durée, et ses décennies : lues une fois la page là, sans en retarder rien.
  const { data: libraryFacts } = useLibraryFacts(libraryId, hasActiveFilters ? undefined : rows.total, !loading);
  const kept = useRef(libraryFacts);
  if (libraryFacts) kept.current = libraryFacts;
  const decades = kept.current?.decades ?? null;
  const facts = useMemo(() => {
    if (loading && total === undefined) return [t("library:loading")];
    const titles = t("library:titles", { count: total ?? 0 });
    // Filtrée, la durée ne serait pas celle de ce qu'on voit ; pas encore lue, elle garde sa place.
    if (hasActiveFilters || (libraryFacts && libraryFacts.minutes === null)) return [titles];
    return [titles, libraryFacts?.minutes ? t("mue:library.whole", { time: tvDuration(libraryFacts.minutes) }) : ""];
  }, [t, loading, total, hasActiveFilters, libraryFacts]);

  const model = useMemo(
    () => ({
      choiceOf: (key: LibraryFilterKey, f: typeof filters) => choiceOf(t, key, f, { genres, group: mode, decades }),
      apply: applyOption,
      menu: { of: (f: typeof filters) => filterMenuOf(t, f, { library: title, count: total ?? 0, genres }), toggle: toggleCriterion, clear: clearFilters },
    }),
    [t, genres, mode, decades, title, total],
  );
  const sheets = useFilterSheets(filters, update, focus, model);
  const { openSheet } = sheets;
  const pills = useMemo(() => pillsOf(t, filters, genres, mode), [t, filters, genres, mode]);
  const pickRandom = useRandomTitle(libraryId, filters);
  const onPressPill = useCallback((key: LibraryFilterKey) => {
    if (filterPillPress(key) === "random") pickRandom();
    else openSheet(key);
  }, [pickRandom, openSheet]);
  // « Tout effacer » depuis le vide : les rangées revenues ne sont pas encore comptées — la pastille de tête, d'où BAS y mène.
  const clearFocus = useClearAllFocus(focus);
  const onClearAll = useCallback(() => {
    clearFocus(LIBRARY_LOADING_ENTRY);
    update(clearFilters);
  }, [clearFocus, update]);

  useLibraryLoadReprise(focus, { loading, items: shown }, first);
  useWallReprise(focus, { rainbow, ready: rainbow && !loading && !sheets.covering && shown > 0 });
  // Le mode de mesure (Android TV, éteint par défaut) : la bibliothèque est prête.
  usePerfReady("bibliothèque", !loading);

  // Ce que le volet ouvert COUVRE reste tel quel jusqu'à la fin de son fondu de
  // sortie (Android TV) : un choix ne redessine que la liste.
  const under = useHeldWhile({ facts, pills, groups, base: rows.base, loading, noResults, status, rainbow, wall: wall.view }, HOLD_UNDER_SHEET && sheets.covering);
  const rowsNode = useMemo(
    () => (under.groups ? <LibraryGroupRows libraryId={libraryId} groups={under.groups} base={under.base} platformIds={filters.platformIds} actions={actions} /> : null),
    [libraryId, under.groups, under.base, filters.platformIds, actions],
  );
  const wallView = useMemo(
    () => (under.rainbow ? { ...under.wall, onPressCard: actions.onPressCard, onLongPressCard: actions.onLongPressCard } : null),
    [under.rainbow, under.wall, actions.onPressCard, actions.onLongPressCard],
  );

  return (
    <RedesignScreen screen={screen}>
      <GridSettleProvider value={wallSettled}>
        <LibraryView
          nav={screen.nav}
          title={title}
          facts={under.facts}
          pills={under.pills}
          rows={rowsNode}
          wall={wallView}
          loading={under.loading}
          noResults={under.noResults}
          status={under.status}
          sheet={sheets.sheet}
          onPressPill={onPressPill}
          onClearAll={onClearAll}
          onSheetOption={sheets.onSheetOption}
          onSheetRow={sheets.onSheetRow}
          onSheetClear={sheets.onSheetClear}
          onSheetApply={sheets.onSheetApply}
          onSheetClose={sheets.closeSheet}
          onSheetExited={sheets.onSheetExited}
        />
      </GridSettleProvider>
      {actions.sheet}
    </RedesignScreen>
  );
}
