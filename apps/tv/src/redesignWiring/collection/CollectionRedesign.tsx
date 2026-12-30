import { useCallback, useEffect, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useFavoritesAll, useWatchlistAll } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { DEFAULT_LIST_GROUP, EVENING_KEY, GRID_FIRST_KEY, collectionEntryKey, groupItems, moviesMinutes, tvDuration } from "@tentacle-tv/tv-core";
import { railNavigate } from "../../navigation/railNavigate";
import { RENDER } from "../../redesign/render/renderProfile";
import { CollectionView } from "../../redesign/screens/collection/CollectionView";
import type { StatusPanelProps } from "../../redesign/screens/shared/StatusPanel";
import { paletteOfItem } from "../cards/cardArtwork";
import { ListGroupRows, groupableOf, listRowKey } from "../groups/ListGroupRows";
import { useRowCardActions } from "../groups/useRowCardActions";
import { RedesignScreen } from "../screen/RedesignScreen";
import { useHeldWhile } from "../screen/useHeldWhile";
import { useRedesignScreen } from "../screen/useRedesignScreen";
import { collectionGroupLabel } from "./collectionFilterModel";
import { useCollectionSheets, useCollectionSort, type CollectionKind as Kind } from "./useCollectionFilters";
import { eveningItems, useEveningStart } from "./useEveningStart";

interface CollectionQuery {
  data: MediaItem[] | undefined;
  isLoading: boolean;
  isError: boolean;
  refetch: () => unknown;
}

const goHome = () => railNavigate("Home");
const goSearch = () => railNavigate("Search");
const TICKS_PER_MINUTE = 600_000_000;

/** Android TV : les rangées sous un volet ouvert ne suivent pas chaque choix
 *  (profil `holdUnderPanels`, comme la bibliothèque). */
const HOLD_UNDER_SHEET = RENDER.holdUnderPanels;

/**
 * Ma liste et Mes favoris (artefact « Mue TV », `ma-liste` et `favoris`) : toute
 * la liste EN RANGÉES, chaque titre dans une seule (`ListGroupRows`, tv-core
 * `groups/listGroups.ts`), sur les requêtes de toujours (`useWatchlistAll`,
 * `Filters=Likes` ; `useFavoritesAll`, `Filters=IsFavorite`).
 *
 * Ma liste s'ouvre sur « Lancer la soirée » : ses titres pas encore vus se lisent
 * à la suite. « Ranger par » règle ses rangées et leur tri. Elle porte les
 * couleurs du titre qui se lirait d'abord. Vide, une page dit comment la remplir
 * et offre deux sorties ; une erreur se dit, au lieu d'une liste vide.
 */
function CollectionRedesign({ kind, query }: { kind: Kind; query: CollectionQuery }) {
  const { t } = useTranslation();
  const watchlist = kind === "watchlist";
  const { data, isLoading, isError, refetch } = query;
  const sort = useCollectionSort(kind, data);
  const { state, visible } = sort;
  const actions = useRowCardActions();
  const mode = state.groupBy ?? DEFAULT_LIST_GROUP;
  const groups = useMemo(() => groupItems(visible.map(groupableOf), mode), [visible, mode]);
  const { register } = actions;
  useEffect(() => register(visible), [register, visible]);
  const startEvening = useEveningStart(visible);

  const loading = isLoading && !data;
  const retry = useCallback(() => void refetch(), [refetch]);
  const status: StatusPanelProps | null = isError && !data
    ? {
        kind: "error",
        title: t("common:contentErrorTitle"),
        message: t("common:contentErrorMessage"),
        primary: { label: t("common:retry"), icon: "refresh", onPress: retry },
        secondary: { label: t("common:backHome"), icon: "home", onPress: goHome },
      }
    : null;
  const nothing = !loading && !status && visible.length === 0;
  const empty = useMemo(
    () => (nothing
      ? { title: t(watchlist ? "common:emptyWatchlist" : "common:emptyFavorites"), message: t(watchlist ? "library:emptyListTv" : "library:emptyFavoritesTv"), explore: t("library:exploreHome"), find: t("library:findTitle") }
      : null),
    [nothing, watchlist, t],
  );

  // « 7 titres, 7 h 26. « Lancer la soirée » les lit à la suite. »
  const note = useMemo(() => {
    if (loading) return " ";
    const titles = t("library:titles", { count: visible.length });
    if (!watchlist) return titles;
    const minutes = moviesMinutes(visible.map((item) => ({ movie: item.Type === "Movie", minutes: (item.RunTimeTicks ?? 0) / TICKS_PER_MINUTE })));
    return t("library:eveningHint", { count: visible.length, facts: minutes ? `${titles}, ${tvDuration(minutes)}` : titles });
  }, [loading, visible, watchlist, t]);
  const groupValue = collectionGroupLabel(t, state);
  const tools = useMemo(
    () => (watchlist && !loading ? { evening: t("mue:library.evening"), group: t("library:groupBy"), groupValue } : null),
    [watchlist, loading, groupValue, t],
  );
  const palette = useMemo(() => {
    if (!watchlist || visible.length === 0) return null;
    return paletteOfItem(eveningItems(visible)[0] ?? visible[0]);
  }, [watchlist, visible]);

  const first = watchlist ? EVENING_KEY : groups[0] ? `${listRowKey(groups[0])}:0` : GRID_FIRST_KEY;
  const screen = useRedesignScreen({
    railKey: watchlist ? "Watchlist" : "Favorites",
    entryKey: collectionEntryKey({ failed: status !== null, empty: empty !== null, cards: visible.length }, first),
    rewindRows: true,
  });
  const sheets = useCollectionSheets(t, sort, screen.focus);
  const { openSheet } = sheets;
  const openGroup = useCallback(() => openSheet("group"), [openSheet]);
  // Ce que le volet COUVRE reste tel quel jusqu'à la fin de son fondu (cf. `LibraryRedesign`).
  const under = useHeldWhile({ groups, visible, tools }, HOLD_UNDER_SHEET && sheets.covering);
  const rows = useMemo(
    () => <ListGroupRows groups={under.groups} items={under.visible} actions={actions} titleStays={!watchlist} />,
    [under.groups, under.visible, actions, watchlist],
  );

  return (
    <RedesignScreen screen={screen}>
      <CollectionView
        nav={screen.nav}
        title={t(watchlist ? "common:myList" : "common:myFavorites")}
        note={note}
        palette={palette}
        tools={under.tools}
        rows={rows}
        loading={loading}
        empty={empty}
        status={status}
        onStartEvening={startEvening}
        onOpenGroup={openGroup}
        onExplore={goHome}
        onFind={goSearch}
        sheet={sheets.sheet}
        onSheetOption={sheets.onSheetOption}
        onSheetClose={sheets.closeSheet}
        onSheetExited={sheets.onSheetExited}
      />
      {actions.sheet}
    </RedesignScreen>
  );
}

export function WatchlistRedesign() {
  return <CollectionRedesign kind="watchlist" query={useWatchlistAll()} />;
}

export function FavoritesRedesign() {
  return <CollectionRedesign kind="favorites" query={useFavoritesAll()} />;
}
