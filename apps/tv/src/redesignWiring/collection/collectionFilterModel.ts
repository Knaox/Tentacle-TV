import type { TFunction } from "i18next";
import { COLLECTION_SORTS, DEFAULT_LIST_GROUP, LIST_GROUP_MODES, collectionSortOption, type CollectionFilterState } from "@tentacle-tv/tv-core";
import type { ChoiceSheetModel, SheetOption } from "../../redesign/screens/library/libraryTypes";
import { groupModeLabel } from "../library/libraryFilterModel";

/**
 * « Ranger par » de Ma liste, MIS EN MOTS : le rangement en rangées, puis le tri
 * dans chacune. Les décisions sont celles de tv-core
 * (`focus/collectionFilters.ts`) ; l'ordre lui-même, celui de
 * `filterCollection` (api-client).
 *
 * Le tri par date est celui de l'ARRIVÉE DANS LA BIBLIOTHÈQUE : il porte son
 * propre nom (« Derniers arrivés »), jamais « Derniers ajouts », qui se lirait
 * ici comme les derniers ajouts à la liste — une date qui n'existe pas.
 */
const SORT_LABELS: Readonly<Record<string, { natural: string; reversed: string }>> = {
  DateCreated: { natural: "library:sortArrivalDesc", reversed: "library:sortArrivalAsc" },
  SortName: { natural: "mue:library.sortTitle", reversed: "common:sortTitleDesc" },
  ProductionYear: { natural: "common:sortYear", reversed: "common:sortYearAsc" },
  CommunityRating: { natural: "common:sortRatingDesc", reversed: "common:sortRatingAsc" },
};

export function collectionGroupLabel(t: TFunction, state: CollectionFilterState): string {
  return groupModeLabel(t, state.groupBy ?? DEFAULT_LIST_GROUP);
}

export function collectionChoiceOf(t: TFunction, state: CollectionFilterState): ChoiceSheetModel {
  const mode = state.groupBy ?? DEFAULT_LIST_GROUP;
  const groups: SheetOption[] = LIST_GROUP_MODES.map((id) => ({ id, label: groupModeLabel(t, id), selected: id === mode }));
  const sorts: SheetOption[] = COLLECTION_SORTS.map((sort, index) => {
    const selected = state.sortBy === sort.value;
    const labels = SORT_LABELS[sort.value];
    return {
      id: collectionSortOption(sort.value),
      label: t(selected && state.sortOrder !== sort.order ? labels.reversed : labels.natural),
      selected,
      ...(index === 0 ? { heading: t("library:sort") } : {}),
    };
  });
  return { kind: "choice", filter: "group", title: t("library:groupBy"), options: [...groups, ...sorts] };
}
