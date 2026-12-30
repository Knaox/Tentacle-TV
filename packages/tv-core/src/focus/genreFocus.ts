import { GRID_FIRST_KEY } from "./gridFocus";

/**
 * Le focus de « Parcourir un genre » (« Mue TV ») : le mur d'une bibliothèque,
 * sans croix Retour — la touche suffit. L'arrivée vise la première affiche ;
 * pendant un chargement, « Trier » tient le focus, et la première affiche (ou
 * « Réessayer ») le reprend à son arrivée, tant que personne n'a bougé. Module
 * pur : la plateforme pose le focus et réclame.
 */

/** Ce qui tient le focus tant qu'aucune affiche n'est là. */
export const GENRE_HOLD_KEY = "pill:sort";

export function genreEntryKey(state: { stopped: boolean; items: number }): string {
  if (state.stopped) return "status:primary";
  return state.items > 0 ? GRID_FIRST_KEY : GENRE_HOLD_KEY;
}

/** Les affiches (ou une panne, un vide) viennent d'arriver : qui reprend le focus que « Trier » tenait ? `null` : personne. */
export function genreClaim(state: { stopped: boolean; items: number; moved: boolean; focusedKey: string | null }): string | null {
  if (state.moved || state.focusedKey !== GENRE_HOLD_KEY) return null;
  const entry = genreEntryKey(state);
  return entry === GENRE_HOLD_KEY ? null : entry;
}
