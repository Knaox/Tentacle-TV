import { useMemo } from "react";
import { useQuery } from "@tanstack/react-query";
import { useJellyfinClient, useSearchBrowse, useUserId, type SearchBrowseTarget } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";

/** Le plus que le serveur rende d'un genre. */
const MOST = 200;
/** Des identifiants par lot : une adresse reste courte. */
const LOT = 50;
const STALE_MS = 10 * 60_000;
const NO_ITEMS: MediaItem[] = [];

export type GenreSort = { sortBy: string; sortOrder: string };

/** Ce que l'index de recherche ne dit pas d'un titre : sa date d'ajout, l'empreinte de son affiche. */
type Arrived = Pick<MediaItem, "Id" | "DateCreated"> & { ImageBlurHashes?: unknown };

const RANKS: Readonly<Record<string, (item: MediaItem) => number | string>> = {
  SortName: (item) => item.Name.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase(),
  ProductionYear: (item) => item.ProductionYear ?? 0,
  CommunityRating: (item) => item.CommunityRating ?? 0,
  Runtime: (item) => item.RunTimeTicks ?? 0,
  DateCreated: (item) => item.DateCreated ?? "",
};

/** Les titres dans leur tri ; à égalité, l'ordre du serveur (les mieux notés d'abord). */
export function sortTitles(items: readonly MediaItem[], { sortBy, sortOrder }: GenreSort): MediaItem[] {
  const rank = RANKS[sortBy] ?? RANKS.CommunityRating;
  const turn = sortOrder === "Descending" ? -1 : 1;
  return items
    .map((item, at) => ({ item, at, rank: rank(item) }))
    .sort((a, b) => (a.rank === b.rank ? a.at - b.at : (a.rank < b.rank ? -1 : 1) * turn))
    .map(({ item }) => item);
}

/**
 * Les titres d'un genre ou d'un studio, dans leur tri : ceux de l'index du
 * serveur (`/api/search/genre|studio`, comme au bureau), et ce qu'il n'en dit pas
 * — la date d'ajout, l'empreinte de l'affiche —, lu d'un coup, sans image ni
 * résumé.
 */
export function useGenreWall(target: SearchBrowseTarget, sort: GenreSort) {
  const client = useJellyfinClient();
  const userId = useUserId();
  const { data, isError, refetch } = useSearchBrowse(target, MOST);
  // Les cartes lisent un `MediaItem` : un résultat du moteur en est un sous-ensemble.
  const found = useMemo(() => (data ? data.items.map((hit) => hit.item as unknown as MediaItem) : undefined), [data]);
  const ids = useMemo(() => found?.map((item) => item.Id) ?? [], [found]);
  const { data: arrived } = useQuery<Arrived[]>({
    queryKey: ["genre-arrivals", ids.join(",")],
    enabled: !!userId && ids.length > 0,
    staleTime: STALE_MS,
    queryFn: async () => {
      const lots = Array.from({ length: Math.ceil(ids.length / LOT) }, (_, i) => ids.slice(i * LOT, (i + 1) * LOT));
      const read = await Promise.all(lots.map((lot) => client.fetch<{ Items?: Arrived[] }>(
        `/Users/${userId}/Items?Ids=${lot.join(",")}&Fields=DateCreated&EnableImageTypes=Primary&ImageTypeLimit=1&EnableUserData=false&EnableTotalRecordCount=false`,
      )));
      return read.flatMap((answer) => (answer.Items ?? []).map(({ Id, DateCreated, ImageBlurHashes }) => ({ Id, DateCreated, ImageBlurHashes })));
    },
  });
  const items = useMemo(() => {
    if (!found) return NO_ITEMS;
    const more = new Map((arrived ?? []).map((item) => [item.Id, item]));
    return found.map((item) => ({ ...item, ...more.get(item.Id) }) as MediaItem);
  }, [found, arrived]);
  const sorted = useMemo(() => sortTitles(items, sort), [items, sort]);
  return { items: sorted, total: data?.total, loading: !data && !isError, failed: isError && !data, retry: refetch };
}
