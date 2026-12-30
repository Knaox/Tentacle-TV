import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigation } from "@react-navigation/native";
import type { NativeStackNavigationProp } from "@react-navigation/native-stack";
import { genreEntryKey, pickSort } from "@tentacle-tv/tv-core";
import type { SearchBrowseTarget } from "@tentacle-tv/api-client";
import { SORT_OPTIONS } from "../../hooks/libraryCatalogParams";
import type { RootStackParamList } from "../../navigation/types";
import { useGenreReprise, useLibraryGroups } from "../../platform/tvos/screens/library";
import { GenreView } from "../../redesign/screens/library/GenreView";
import { GridSettleProvider } from "../../redesign/screens/library/gridSettlePort";
import type { LibraryFilterKey } from "../../redesign/screens/library/libraryTypes";
import type { StatusPanelProps } from "../../redesign/screens/shared/StatusPanel";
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
import { useGenreWall, type GenreSort } from "./useGenreWall";

/** Les mieux notés d'abord : l'ordre du serveur, et celui de l'artefact. */
const BEST_FIRST: GenreSort = { sortBy: "CommunityRating", sortOrder: "Descending" };

/**
 * Parcourir un genre ou un studio (artefact « Mue TV », `parcourir`) : un mur
 * d'affiches, dans la bibliothèque. Un morceau de la recherche : « Rechercher »
 * reste actif dans la barre, et Retour y ramène. Aucune croix : la touche suffit.
 * « Trier » règle l'ordre, en mémoire.
 *
 * L'arrivée vise la première affiche ; « Trier » tient le focus en attendant
 * (tv-core `focus/genreFocus`).
 */
export function GenreRedesign({ kind, name }: { kind: "genre" | "studio"; name: string }) {
  const { t } = useTranslation();
  const navigation = useNavigation<NativeStackNavigationProp<RootStackParamList>>();
  const target = useMemo<SearchBrowseTarget>(() => ({ kind, name }), [kind, name]);
  const [sort, setSort] = useState<GenreSort>(BEST_FIRST);
  const { items, total, loading, failed, retry } = useGenreWall(target, sort);
  const cards = useWallCards(items);
  const { source, onFocusCard, onSettled } = useWallTold(items);
  const actions = useRowCardActions();
  const { register } = actions;
  useEffect(() => register(items), [register, items]);

  const goBack = useCallback(() => navigation.goBack(), [navigation]);
  const status: StatusPanelProps | null = failed
    ? { kind: "error", title: t("common:contentErrorTitle"), message: t("common:contentErrorMessage"), primary: { label: t("common:retry"), icon: "refresh", onPress: () => void retry() } }
    : !loading && items.length === 0
      ? { kind: "empty", title: t("common:noResultsLibrary"), primary: { label: t("common:back"), onPress: goBack } }
      : null;

  const stopped = status !== null;
  // Une page poussée : Retour y recule, barre ouverte ou non (`BackScope`).
  const screen = useRedesignScreen({ railKey: "Search", entryKey: genreEntryKey({ stopped, items: items.length }), onReselect: goBack });
  const { focus } = screen;
  useLibraryGroups(focus);
  const settled = useGridColumnEntries(focus, items.length);
  useGenreReprise(focus, { stopped, items: items.length });

  const model = useMemo(
    () => ({
      choiceOf: (key: LibraryFilterKey, state: GenreSort) => (key === "sort" ? sortChoice(t, state) : null),
      apply: (state: GenreSort, _key: LibraryFilterKey, id: string) => {
        const option = SORT_OPTIONS.find((s) => s.value === id);
        return option ? pickSort(state, option) : state;
      },
    }),
    [t],
  );
  const sheets = useFilterSheets(sort, setSort, focus, model);
  const { openSheet } = sheets;
  const openSort = useCallback(() => openSheet("sort"), [openSheet]);

  const here = useMemo(() => ({ label: name, count: total === undefined ? undefined : t("library:titles", { count: total }) }), [name, total, t]);
  const pill = useMemo(() => ({ label: t("library:sort"), value: sortLabel(t, sort) }), [t, sort]);
  // La page porte les couleurs de son premier titre, quel que soit le tri choisi ensuite.
  const best = useMemo(() => items.reduce<(typeof items)[number] | null>((top, item) => (top && (top.CommunityRating ?? 0) >= (item.CommunityRating ?? 0) ? top : item), null), [items]);
  const palette = useMemo(() => (best ? paletteOfItem(best) : null), [best]);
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
          onOpenSort={openSort}
          sheet={sheets.sheet}
          onSheetOption={sheets.onSheetOption}
          onSheetClose={sheets.closeSheet}
          onSheetExited={sheets.onSheetExited}
        />
      </GridSettleProvider>
      {actions.sheet}
    </RedesignScreen>
  );
}
