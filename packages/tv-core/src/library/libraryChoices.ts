import { DEFAULT_LIBRARY_GROUP, type LibraryGroupMode } from "../groups/groupModel";

/**
 * Les CHOIX d'une bibliothèque (artefact « Mue TV », le volet « Filtrer » et
 * les listes qu'il ouvre) : l'ordre de ses lignes, les années et les notes
 * proposées, le tri qu'on retouche. Module pur.
 */

/** Les lignes du volet « Filtrer », dans l'ordre de l'écran. */
export const FILTER_CRITERIA = ["status", "favorites", "genres", "years", "rating", "platforms"] as const;
export type FilterCriterion = (typeof FILTER_CRITERIA)[number];

/** Plusieurs valeurs à la fois : la liste reste ouverte ; les autres se choisissent et se referment. */
export const isManyChoice = (criterion: string): boolean => criterion === "genres" || criterion === "platforms";

/** Les notes proposées, sur 10 : « 6 et plus », « 7 et plus », « 8 et plus ». */
export const RATING_FLOORS: readonly number[] = [6, 7, 8];

/** La plus ancienne décennie proposée seule ; avant elle, « Avant 1950 ». */
export const OLDEST_DECADE = 1950;

/** Un choix d'années : une décennie, ou tout ce qui précède la plus ancienne. */
export interface YearChoice {
  id: string;
  from: number | null;
  to: number;
  /** La décennie, ou `null` pour « Avant … ». */
  decade: number | null;
}

/** La première année du choix « Avant … » : aucune, tout ce qui précède. */
export const BEFORE_ID = "before";

/**
 * Les décennies où la bibliothèque a des titres, de la plus récente à la plus
 * ancienne, puis « Avant 1950 » s'il y en a. `years` inconnu : toutes.
 */
export function yearChoices(currentYear: number, decades: ReadonlySet<number> | null): YearChoice[] {
  const choices: YearChoice[] = [];
  for (let decade = Math.floor(currentYear / 10) * 10; decade >= OLDEST_DECADE; decade -= 10) {
    if (!decades || decades.has(decade)) choices.push({ id: `decade:${decade}`, from: decade, to: decade + 9, decade });
  }
  if (!decades || [...decades].some((decade) => decade < OLDEST_DECADE)) choices.push({ id: BEFORE_ID, from: null, to: OLDEST_DECADE - 1, decade: null });
  return choices;
}

/** Un tri offert : sa valeur, et le sens où il se choisit d'abord. */
export interface SortChoice {
  value: string;
  order: string;
}

/** Choisir un tri, dans son sens d'origine ; le retoucher l'inverse (`PickSort`, `core/…/catalog/browse.rs`). */
export function pickSort(current: { sortBy: string; sortOrder: string }, choice: SortChoice): { sortBy: string; sortOrder: string } {
  const sortOrder = current.sortBy !== choice.value ? choice.order : current.sortOrder === "Descending" ? "Ascending" : "Descending";
  return { sortBy: choice.value, sortOrder };
}

/** Une bibliothèque sans genres (métadonnées absentes) se range par lettres. */
export function libraryGroupShown(requested: LibraryGroupMode | undefined, genreCount: number | undefined): LibraryGroupMode {
  const mode = requested ?? DEFAULT_LIBRARY_GROUP;
  return mode === "genre" && genreCount === 0 ? "alpha" : mode;
}
