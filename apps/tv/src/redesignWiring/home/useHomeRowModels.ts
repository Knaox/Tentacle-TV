import { useMemo } from "react";
import type { TFunction } from "i18next";
import { useTranslation } from "react-i18next";
import { useQueries } from "@tanstack/react-query";
import {
  latestItemsQueryOptions,
  recoRowTitleText,
  useFavorites,
  useJellyfinClient,
  useLibraries,
  useNextUp,
  useResumeItems,
  useSeriesRatings,
  useUserId,
  useWatchedItems,
  useWatchlist,
  type RecoRowItem,
} from "@tentacle-tv/api-client";
import { missingSeriesRatingIds, type MediaItem } from "@tentacle-tv/shared";
import { cardPressOf, holdPanelOf, latestTitleOf, tvHomeRowShown, tvRecoServedCards, type CardPress, type HoldPanel, type HomeRowKind as RowKind } from "@tentacle-tv/tv-core";
import type { HomeRowModel } from "../../redesign/screens/home/HomeView";
import { useTVHomeRows } from "../../components/home/useTVHomeRows";
import { useCardLists } from "../cards/cardModels";
import { episodeOfSeries, itemSubtitle, latestCardLines, latestSubtitle, titledByEpisode, watchedSubtitle, yearOf } from "./homeSubtitles";
import { cardFactsOf } from "../cards/cardFacts";
import type { AbsentTitle } from "../vigie/absentTitle";
import { useRecoAbsent } from "../vigie/useRecoAbsent";
import type { VigieGate } from "../vigie/useVigieGate";
import { useHomeRecoSource } from "./useHomeRecoSource";

/**
 * Les rangées de l'accueil refondu, dans l'ordre de la mise en page du COMPTE
 * (`useTVHomeRows` : celle que le web édite, réconciliée avec les
 * bibliothèques), aux titres et aux formats de l'artefact « Mue TV » : les
 * derniers ajouts de chaque bibliothèque (« Derniers films »), Ma liste, les
 * rangées recommandées en AFFICHES (OK = la fiche) ; « Déjà vu » et « Prochains
 * épisodes » en vignettes 16:9 (OK = la lecture d'un épisode, la fiche d'un
 * film). « Reprendre » est la bande de la scène (tv-core `hero/homeRows`) ; elle
 * ne redevient une rangée que si la scène montre autre chose.
 *
 * Chaque carte garde l'item qu'elle montre (`targetOf`) : l'appui, l'appui
 * long et la lumière du fond en partent. Ce que font OK et l'appui maintenu
 * est la règle de tv-core (`cards/cardPress`, `cards/cardHold`), selon la
 * rangée. Garde Vigie ouverte, une rangée reco garde ses titres HORS
 * bibliothèque, grisés, à leur place (`useRecoAbsent`) : OK les demande.
 */

interface HomeCardGestures {
  /** La recommandation derrière la carte (rangées `reco:`). */
  reco?: RecoRowItem;
  /** Ce que fait OK : lire (vignettes 16:9), la fiche (d'une reco : celle de son item), ou la demande d'un absent. */
  press: CardPress;
  /** Le panneau qu'ouvre l'appui maintenu ; `null` : pas d'appui maintenu. */
  panel: HoldPanel | null;
}

/** Un item de la bibliothèque, ou un titre recommandé à demander. */
export type HomeCardTarget =
  | (HomeCardGestures & { item: MediaItem; absent?: undefined })
  | (HomeCardGestures & { item?: undefined; absent: AbsentTitle; reco: RecoRowItem });

/** OK et l'appui maintenu sur une carte de cette rangée. */
const gesturesOf = (row: RowKind, item?: MediaItem) => ({
  press: cardPressOf({ surface: "homeRow", row, film: item?.Type === "Movie" }),
  panel: holdPanelOf({ surface: "homeRow", row }),
});
/** Un titre recommandé HORS bibliothèque : OK le demande, l'appui maintenu ouvre son panneau. */
const absentGestures = {
  press: cardPressOf({ surface: "homeRow", row: "reco", absent: true }),
  panel: holdPanelOf({ surface: "homeRow", row: "reco", absent: true }),
};

export interface HomeRowsModel {
  rows: HomeRowModel[];
  targetOf: (rowKey: string, cardId: string) => HomeCardTarget | undefined;
  /** Les données qui décident de l'état de l'écran. */
  resume: MediaItem[] | undefined;
}

/** `sceneResumes` : la scène montre déjà les reprises. */
export function useHomeRowModels(gate: VigieGate | null, sceneResumes: boolean): HomeRowsModel {
  const { t } = useTranslation();
  // Les titres des rangées reco : ceux du web (`recoRowTitleText`, thème compris).
  const { t: tReco, i18n } = useTranslation("reco");
  const client = useJellyfinClient();
  const userId = useUserId();
  const { rows: layout } = useTVHomeRows();
  const has = (key: string) => layout.some((row) => row.key === key);

  const resume = useResumeItems().data;
  const nextUp = useNextUp().data;
  const watched = useWatchedItems().data;
  const watchlist = useWatchlist().data;
  const favorites = useFavorites({ enabled: has("favorites") }).data;
  const { data: libraries } = useLibraries();

  // Les derniers ajouts de CHAQUE bibliothèque de la mise en page, d'un coup —
  // même clé et même regroupement que `useLatestItems` (un seul cache).
  const libraryRows = useMemo(
    () =>
      layout.flatMap((row) => {
        if (!row.key.startsWith("library:")) return [];
        const library = libraries?.find((lib) => lib.Id === row.key.slice("library:".length));
        return library ? [{ key: row.key, id: library.Id, name: library.Name, collectionType: library.CollectionType }] : [];
      }),
    [layout, libraries],
  );
  const latest = useQueries({
    queries: libraryRows.map((lib) => latestItemsQueryOptions(client, userId, lib.id, { collectionType: lib.collectionType })),
  });
  const latestData = latest.map((query) => query.data as MediaItem[] | undefined);
  const latestStamp = latest.map((query) => query.dataUpdatedAt).join("|");

  const recoRows = useHomeRecoSource(layout, gate !== null);
  const absentRecos = useMemo(() => recoRows.flatMap((row) => row.recos.filter((reco) => reco.jellyfinItemId === null)), [recoRows]);
  const absent = useRecoAbsent(gate, absentRecos);

  // Les notes que les tuiles de lot (« +3 épisodes ») n'ont pas, en une requête.
  const missing = useMemo(
    () => missingSeriesRatingIds(latestData.flatMap((items) => items ?? [])),
    // eslint-disable-next-line react-hooks/exhaustive-deps -- `latestStamp` résume les données des lots
    [latestStamp],
  );
  const seriesRatings = useSeriesRatings(missing);
  const lists = useCardLists(seriesRatings);

  return useMemo(() => {
    const targets = new Map<string, Map<string, HomeCardTarget>>();
    const register = (rowKey: string, items: readonly MediaItem[], row: RowKind) =>
      targets.set(rowKey, new Map(items.map((item) => [item.Id, { ...gesturesOf(row, item), item }])));
    const language = i18n.language;
    const rows: HomeRowModel[] = [];

    for (const { key } of layout) {
      if (!tvHomeRowShown(key, sceneResumes)) continue;
      if (key === "resume") {
        const items = resume ?? [];
        const subtitle = (item: MediaItem) => cardFactsOf(item, t, language);
        rows.push({ key, title: t("common:resumeWatching"), variant: "landscape", cards: lists(key, items, { variant: "landscape", subtitle }) });
        register(key, items, "resume");
      } else if (key === "nextUp" || key === "watched") {
        // La vignette de l'ÉPISODE (repli : son fond, puis celui de la série —
        // `resolveBannerImage`, la règle du bureau) ; sa note, pas celle de la série.
        const items = (key === "nextUp" ? nextUp : watched) ?? [];
        const title = key === "nextUp" ? t("common:nextEpisodes") : t("cards:status.watched");
        const subtitle = (item: MediaItem) => (key === "nextUp" ? episodeOfSeries(item, language) : watchedSubtitle(item, t, language));
        rows.push({ key, title, variant: "landscape", cards: lists(key, items, { variant: "landscape", subtitle }, titledByEpisode) });
        register(key, items, key);
      } else if (key === "watchlist" || key === "favorites") {
        const items = (key === "watchlist" ? watchlist : favorites) ?? [];
        const title = key === "watchlist" ? t("common:myList") : t("common:myFavorites");
        rows.push({ key, title, variant: "poster", cards: lists(key, items, { variant: "poster", subtitle: (item) => itemSubtitle(item, false, language) }) });
        register(key, items, key);
      } else if (key.startsWith("library:")) {
        const index = libraryRows.findIndex((lib) => lib.key === key);
        const items = index >= 0 ? latestData[index] ?? [] : [];
        const name = index >= 0 ? libraryRows[index].name : "";
        rows.push({
          key,
          title: latestRowTitle(name, t),
          variant: "poster",
          cards: lists(key, items, { variant: "poster", subtitle: (item) => latestSubtitle(item, t, language) }, latestCardLines),
        });
        register(key, items, "library");
      } else if (key.startsWith("reco:")) {
        const source = recoRows.find((row) => row.layoutKey === key);
        if (!source) continue;
        const byItem = new Map(source.entries.map((entry) => [entry.item.Id, entry.reco]));
        const items = source.entries.map((entry) => entry.item);
        const libraryCards = lists(key, items, { variant: "poster", subtitle: yearOf }, (item, card) =>
          byItem.get(item.Id)?.exploration ? { ...card, badge: t("reco:explorationBadge") } : card,
        );
        const rowTargets = new Map<string, HomeCardTarget>(
          source.entries.map((entry) => [entry.item.Id, { item: entry.item, reco: entry.reco, ...gesturesOf("reco", entry.item) }]),
        );
        // L'ordre servi : les cartes de la bibliothèque et les titres à demander, mêlés à leur place.
        const libraryById = new Map(libraryCards.map((card) => [card.id, card]));
        const cards = tvRecoServedCards(source.recos, (id) => libraryById.get(id), (reco) => {
          const card = absent?.cardOf(reco);
          const wanted = card ? absent?.titleOf(card.id) : undefined;
          if (!card || !wanted) return undefined;
          rowTargets.set(card.id, { item: undefined, absent: wanted, reco, ...absentGestures });
          return card;
        });
        rows.push({ key, title: recoRowTitleText(source.row, tReco, { locale: i18n.language }), variant: "poster", cards });
        targets.set(key, rowTargets);
      }
    }
    const targetOf = (rowKey: string, cardId: string) => targets.get(rowKey)?.get(cardId);
    return { rows: rows.filter((row) => row.cards.length > 0), targetOf, resume };
    // eslint-disable-next-line react-hooks/exhaustive-deps -- `latestStamp` résume `latestData`
  }, [layout, sceneResumes, resume, nextUp, watched, watchlist, favorites, libraryRows, latestStamp, recoRows, absent, lists, t, tReco, i18n.language]);
}

/** « Derniers films », « Dernières séries » ; « Derniers ajouts — Chez Mamie » pour un nom à soi. */
function latestRowTitle(name: string, t: TFunction): string {
  const known = latestTitleOf(name);
  if (!known) return t("common:latestAdditions", { name });
  return t(known.agreement === "masculine" ? "cards:latestMasculine" : "cards:latestFeminine", { name: known.name });
}
