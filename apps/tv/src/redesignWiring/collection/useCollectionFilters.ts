import { useCallback, useMemo, useState } from "react";
import type { TFunction } from "i18next";
import { filterCollection } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { DEFAULT_COLLECTION_FILTERS, applyCollectionOption, type CollectionFilterState } from "@tentacle-tv/tv-core";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import { useLibraryGroups } from "../../platform/tvos/screens/library";
import type { LibraryFilterKey } from "../../redesign/screens/library/libraryTypes";
import { useFilterSheets, type FilterSheets } from "../library/useFilterSheets";
import { collectionChoiceOf } from "./collectionFilterModel";

export type CollectionKind = "watchlist" | "favorites";

/** La mémoire de session, PAR liste — comme celle des bibliothèques
 *  (`libraryCatalogParams`) : revenir sur Ma liste retrouve son rangement et son
 *  tri, redémarrer l'app les oublie. Jamais sur le disque. */
const memory = new Map<CollectionKind, CollectionFilterState>();

const NO_ITEMS: MediaItem[] = [];

/**
 * Le rangement et le tri d'une liste : l'état, retenu pour la session, et la
 * liste triée — EN MÉMOIRE par `filterCollection`, la règle du bureau et du
 * mobile : elle est chargée d'un bloc, sous la clé du cache optimiste, qu'une
 * source paginée casserait.
 */
export function useCollectionSort(kind: CollectionKind, items: MediaItem[] | undefined) {
  const [state, setState] = useState<CollectionFilterState>(() => memory.get(kind) ?? DEFAULT_COLLECTION_FILTERS);
  const update = useCallback((effect: (s: CollectionFilterState) => CollectionFilterState) => {
    setState((current) => {
      const next = effect(current);
      memory.set(kind, next);
      return next;
    });
  }, [kind]);
  const visible = useMemo(
    () => filterCollection(items ?? NO_ITEMS, { search: "", type: "all", genres: [], yearFrom: null, yearTo: null, ratingMin: null, statusFilter: null, sortBy: state.sortBy, sortOrder: state.sortOrder }),
    [items, state.sortBy, state.sortOrder],
  );
  return { state, update, visible };
}

export type CollectionSort = ReturnType<typeof useCollectionSort>;

/** Le volet « Ranger par » de Ma liste, avec les gestes et le focus d'une bibliothèque. */
export function useCollectionSheets(t: TFunction, { state, update }: CollectionSort, focus: FocusStore): FilterSheets {
  useLibraryGroups(focus);
  const model = useMemo(
    () => ({
      choiceOf: (key: LibraryFilterKey, s: CollectionFilterState) => (key === "group" ? collectionChoiceOf(t, s) : null),
      apply: (s: CollectionFilterState, _key: LibraryFilterKey, id: string) => applyCollectionOption(s, id),
    }),
    [t],
  );
  return useFilterSheets(state, update, focus, model);
}
