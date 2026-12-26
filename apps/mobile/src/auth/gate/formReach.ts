/** Ce qui reste au-dessus du champ où l'on tape : son libellé, et un peu d'air. */
const ABOVE_FIELD = 44;

/**
 * Où faire défiler une porte quand le clavier s'ouvre : jusqu'au bout, pour que le bouton soit sous le pouce, mais
 * jamais au point de cacher le champ où l'on tape (petit écran, long formulaire). Tout en points, dans le contenu.
 */
export function formReach(place: { content: number; view: number; fieldTop: number }): number {
  const end = Math.max(0, place.content - place.view);
  return Math.max(0, Math.min(end, place.fieldTop - ABOVE_FIELD));
}
