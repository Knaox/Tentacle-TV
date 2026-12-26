/**
 * UNE LISTE PAR PAGES (une grille, une recherche) : la même demande, dont un champ avance.
 *
 *   const grid = useCorePages((pageStart) => ({ domain: "library", type: "browseCards", …, pageStart }),
 *     { first: 0, next: (page) => page.nextStart });
 */
import { useCallback } from "react";
import type { AnswerOf, Intent } from "@tentacle-tv/core";
import { useInfiniteQuery, useQueryClient, type InfiniteData } from "@tanstack/react-query";
import { askOrRefuse } from "./askOrRefuse";
import { attachCoreData, readOptions } from "./coreData";
import { corePagesKey } from "./coreKey";
import { useCoreScreenActive } from "./coreScreenActive";
import { patience, told, type CoreQueryBase, type CoreQueryStatus } from "./useCoreQuery";

export interface CorePages<Page> extends CoreQueryBase {
  status: CoreQueryStatus;
  /** Les pages lues, dans l'ordre ; vide tant qu'aucune n'est là. */
  pages: Page[];
  hasMore: boolean;
  loadingMore: boolean;
  /** La page suivante ; sans effet s'il n'y en a plus, ou si elle arrive déjà. */
  more: () => void;
}

const NONE: never[] = [];

export function useCorePages<const I extends Intent, Cursor>(
  /** La demande d'une page ; `null` : rien à demander encore. */
  intentOf: (cursor: Cursor) => I | null,
  options: { first: Cursor; next: (page: AnswerOf<I>, pages: AnswerOf<I>[]) => Cursor | null | undefined; enabled?: boolean },
): CorePages<AnswerOf<I>> {
  const client = useQueryClient();
  const data = attachCoreData(client);
  const active = useCoreScreenActive();
  const first = intentOf(options.first);
  const result = useInfiniteQuery<AnswerOf<I>, Error, InfiniteData<AnswerOf<I>, Cursor>, readonly unknown[], Cursor>({
    queryKey: first ? corePagesKey(first) : ["core", null, "pages"],
    queryFn: ({ pageParam }) => askOrRefuse(intentOf(pageParam as Cursor) as I),
    initialPageParam: options.first,
    getNextPageParam: (page, pages) => options.next(page, pages),
    enabled: first !== null && options.enabled !== false,
    subscribed: active,
    refetchInterval: patience,
    ...readOptions(data, first),
  });
  const { fetchNextPage, hasNextPage, isFetchingNextPage } = result;
  const more = useCallback(() => {
    if (hasNextPage && !isFetchingNextPage) void fetchNextPage();
  }, [fetchNextPage, hasNextPage, isFetchingNextPage]);
  const { status, code, refreshing, reload } = told(result);
  return {
    status, code, reload, more,
    refreshing: refreshing && !isFetchingNextPage,
    pages: result.data?.pages ?? NONE,
    hasMore: hasNextPage,
    loadingMore: isFetchingNextPage,
  };
}
