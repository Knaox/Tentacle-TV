import { LIST_GROUP_MODES, type ListGroupMode } from "../groups/groupModel";
import { pickSort } from "../library/libraryChoices";

/**
 * Ma liste et les Favoris d'un téléviseur (« Mue TV ») : le RANGEMENT, posé par
 * « Ranger par », et le TRI dans chaque rangée. Module pur : l'écran tient
 * l'état, la règle de tri est celle de `filterCollection` (api-client), commune
 * au web, au bureau et au mobile. Les deux boutons de Ma liste, « Lancer la
 * soirée » puis « Ranger par » ; Mes favoris n'en a pas.
 *
 * Le tri par date est celui de l'ARRIVÉE DANS LA BIBLIOTHÈQUE (`DateCreated`
 * de Jellyfin), jamais une « date d'ajout à la liste » : ni Jellyfin (un
 * `Likes` ou un `IsFavorite` ne porte aucune date) ni le serveur Tentacle ne
 * la gardent. C'est l'ordre que la liste avait déjà — le défaut.
 */

export interface CollectionFilterState {
  sortBy: string;
  sortOrder: "Ascending" | "Descending";
  /** Absent : par type. */
  groupBy?: ListGroupMode;
}

/** « Lancer la soirée » : l'entrée de Ma liste. */
export const EVENING_KEY = "pill:evening";

/**
 * Les critères, chacun avec son ordre NATUREL — ceux du bureau et du mobile
 * (`filterCollection` ne sait trier que ceux-là).
 */
export const COLLECTION_SORTS = [
  { value: "DateCreated", order: "Descending" },
  { value: "SortName", order: "Ascending" },
  { value: "ProductionYear", order: "Descending" },
  { value: "CommunityRating", order: "Descending" },
] as const;

/** Le défaut : l'ordre que la liste a toujours eu — les arrivées récentes d'abord. */
export const DEFAULT_COLLECTION_FILTERS: CollectionFilterState = {
  sortBy: "DateCreated",
  sortOrder: "Descending",
};

/** L'option d'un tri, dans le volet « Ranger par » (à la suite des rangements). */
const SORT_OPTION = "sort:";
export const collectionSortOption = (sortBy: string): string => `${SORT_OPTION}${sortBy}`;

/** Un choix du volet « Ranger par » : un rangement, ou un tri (retouché, il s'inverse). */
export function applyCollectionOption(state: CollectionFilterState, id: string): CollectionFilterState {
  if (id.startsWith(SORT_OPTION)) {
    const sort = COLLECTION_SORTS.find((s) => s.value === id.slice(SORT_OPTION.length));
    if (!sort) return state;
    const picked = pickSort(state, sort);
    return { ...state, sortBy: picked.sortBy, sortOrder: picked.sortOrder === "Ascending" ? "Ascending" : "Descending" };
  }
  const groupBy = LIST_GROUP_MODES.find((mode) => mode === id);
  return groupBy ? { ...state, groupBy } : state;
}
