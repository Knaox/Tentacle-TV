import { libraryIdOf, navEntryOf } from "../nav/railKeys";
import { GRID_FIRST_KEY } from "./gridFocus";

/**
 * Le focus de la BIBLIOTHÈQUE d'un téléviseur (« Mue TV ») — ses quatre
 * pastilles (Ranger par, Filtrer, Trier, Au hasard), le volet « Filtrer » et la
 * liste qu'il ouvre par-dessus, ses rangées ou son mur. Module pur : la
 * plateforme pose le focus, verrouille, réclame.
 */

/** La pastille de tête (« Ranger par », depuis les rangées de la carte qui
 *  s'ouvre) : elle tient le focus pendant un premier chargement. */
export const LIBRARY_LOADING_ENTRY = "pill:group";

/** Les pastilles (un groupe qui mémorise) et le vide des filtres trop serrés. */
export const LIBRARY_FILTERS_GROUP = "filters";
export const LIBRARY_EMPTY_GROUP = "library:empty";
export const LIBRARY_EMPTY_ACTION = "empty:primary";
export const isLibraryEmptyKey = (key: string): boolean => key.startsWith("empty:");

/**
 * L'entrée de la bibliothèque (BI-1) : le panneau d'état (erreur, bibliothèque
 * vide), la pastille de tête pendant le chargement, la première affiche, la
 * sortie du vide des filtres trop serrés (« Tout effacer »).
 */
export function libraryEntryKey(state: { status: boolean; loading: boolean; items: number; noResults: boolean }, first: string = GRID_FIRST_KEY): string {
  if (state.status) return "status:primary";
  if (state.loading) return LIBRARY_LOADING_ENTRY;
  if (state.items > 0) return first;
  return state.noResults ? LIBRARY_EMPTY_ACTION : LIBRARY_LOADING_ENTRY;
}

/** Un focus qui annule la reprise du premier chargement : ailleurs que la pastille de tête, hors navigation. */
export function libraryFocusMoved(focusedKey: string, inNavigation: boolean): boolean {
  return focusedKey !== LIBRARY_LOADING_ENTRY && !inNavigation;
}

/**
 * Premier chargement (BI-2) : les affiches arrivées, la première reprend le
 * focus à la pastille de tête — si personne n'a bougé entre-temps.
 */
export function libraryClaimAfterLoad(state: { loading: boolean; items: number; moved: boolean; focusedKey: string | null }, first: string = GRID_FIRST_KEY): string | null {
  if (state.loading || state.items === 0 || state.moved || state.focusedKey !== LIBRARY_LOADING_ENTRY) return null;
  return first;
}

/**
 * « Ranger par » › Couleur (BI-10) : c'est une autre page qui s'ouvre — le mur
 * rangé, sa première affiche prend le focus à la pastille, si personne n'a bougé.
 * `chosen` : on vient de la choisir ; `ready` : le mur est là, le volet parti.
 */
export function libraryClaimWall(state: { chosen: boolean; ready: boolean; focusedKey: string | null }): string | null {
  return state.chosen && state.ready && state.focusedKey === LIBRARY_LOADING_ENTRY ? GRID_FIRST_KEY : null;
}

/** OK sur une pastille (BI-5) : « Au hasard » ouvre une fiche, les autres leur volet. */
export function filterPillPress(pill: string): "random" | "openSheet" {
  return pill === "random" ? "random" : "openSheet";
}

/**
 * « Tout effacer » (BI-5) : depuis le vide des filtres trop serrés, la première
 * carte revenue ; dans le volet, le focus ne bouge pas (`null`) — rien ne se
 * démonte, on voit les lignes revenir à leur défaut.
 */
export function filterFocusAfterClearAll(focusedKey: string | null, first: string = GRID_FIRST_KEY): string | null {
  return focusedKey === LIBRARY_EMPTY_ACTION ? first : null;
}

/** Un volet, vu d'ici : le volet « Filtrer » et ses lignes, ou une liste de choix. */
export type FilterSheetShape =
  | { kind: "menu"; rows: readonly { readonly key: string }[] }
  | { kind: "choice"; options: readonly { readonly selected: boolean }[] };

/** Le pied du volet « Filtrer » (un guide d'entrée) : « Voir N titres », BAS depuis la dernière ligne (BI-8). */
export const SHEET_FOOTER_GROUP = "sheet:footer";
export const SHEET_APPLY_KEY = "sheet:apply";
export const SHEET_CLEAR_KEY = "sheet:clear";
export const isSheetFooterKey = (key: string): boolean => key === SHEET_APPLY_KEY || key === SHEET_CLEAR_KEY;

/** Une ligne du volet « Filtrer ». */
export const sheetRowKey = (criterion: string): string => `sheet:row:${criterion}`;

/**
 * L'entrée d'un volet à son ouverture (BI-7) : une liste, ce qui est retenu,
 * sinon le premier choix ; « Filtrer », sa première ligne — ou celle dont on
 * referme la liste (`returning`).
 */
export function filterSheetEntryKey(sheet: FilterSheetShape, returning: string | null = null): string {
  if (sheet.kind === "choice") return `sheet:option:${Math.max(0, sheet.options.findIndex((option) => option.selected))}`;
  const row = sheet.rows.find((r) => r.key === returning) ?? sheet.rows[0];
  return row ? sheetRowKey(row.key) : SHEET_APPLY_KEY;
}

/** Tous les éléments focalisables d'un volet (BI-6), dans leur ordre. */
export function filterSheetFocusKeys(sheet: FilterSheetShape): string[] {
  if (sheet.kind === "choice") return sheet.options.map((_, index) => `sheet:option:${index}`);
  return [...sheet.rows.map((row) => sheetRowKey(row.key)), SHEET_APPLY_KEY, SHEET_CLEAR_KEY];
}

/** Le volet effacé, sa Modal retirée : la pastille qui l'avait ouvert reprend le focus (BI-10). */
export const filterPillKey = (filter: string): string => `pill:${filter}`;

/** Le focus qui TIENT sur une bibliothèque, dans la navigation, la prépare (BI-11). */
export const LIBRARY_PREFETCH_DWELL_MS = 300;

/** Les affiches préchargées : deux lignes de six, ce que montre la grille à l'ouverture. */
export const LIBRARY_PREFETCH_POSTERS = 12;

/** La bibliothèque d'une entrée de la navigation focalisée, ou `null` (BI-11). */
export function libraryPrefetchTarget(focusKey: string): string | null {
  const entry = navEntryOf(focusKey);
  return entry ? libraryIdOf(entry) : null;
}
