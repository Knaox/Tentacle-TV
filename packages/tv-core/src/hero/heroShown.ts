/**
 * Les titres de la SCÈNE (l'Accueil, « Pour vous ») : combien, et lequel elle
 * affiche. Ils viennent du mode que le compte a choisi (`heroSource.ts`) ; la
 * bande les commande (`heroStrip.ts`). Rien ne tourne seul.
 *
 * Module pur.
 */

/** Cinq titres : ce que la bande montre d'un coup, et tout ce qu'elle a d'une suggestion. Les reprises vont au-delà (`heroItemsFrom`). */
export const HERO_MAX_ITEMS = 5;

/**
 * Le titre AFFICHÉ : celui que la bande vise dès que son art est réglé (chargé
 * ou en échec) ; sinon le précédent reste — la scène ne se montre jamais à
 * moitié. Plus aucun titre : rien.
 */
export function heroShown<T>(previous: T | null, candidate: T | null, count: number, settled: (item: T) => boolean): T | null {
  if (count === 0) return null;
  return candidate && settled(candidate) ? candidate : previous;
}
