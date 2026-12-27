/** Entre le bouton et le clavier : un peu d'air. */
const BELOW_BUTTON = 16;
/** Ce qui reste au-dessus du champ où l'on tape, sous l'heure : son libellé, et un peu d'air. */
const ABOVE_FIELD = 44;

export interface GatePlace {
  /** La page entière, et ce que l'écran en montre au-dessus du clavier. */
  content: number;
  view: number;
  /** Ce que l'heure et l'îlot occupent en haut de l'écran. */
  top: number;
  /** Le bas du bouton et le haut du champ où l'on tape, dans la page. */
  buttonBottom: number;
  fieldTop: number;
}

/**
 * De combien monte une porte quand le clavier s'ouvre : ce qu'il faut pour voir son BOUTON, pas plus — le titre reste
 * donc entier sous l'heure chaque fois que les deux tiennent. Jamais au point de cacher le champ où l'on tape (petit
 * écran, long formulaire). Tout en points.
 */
export function formReach({ content, view, top, buttonBottom, fieldTop }: GatePlace): number {
  const toButton = buttonBottom + BELOW_BUTTON - view;
  const keepsField = fieldTop - ABOVE_FIELD - top;
  return Math.max(0, Math.min(toButton, keepsField, content - view));
}

export interface PageSize {
  width: number;
  height: number;
}

/**
 * Ce qui vient d'arriver à la page : `turned`, sa largeur a changé (rotation, fenêtre redimensionnée) ; `shorter`, le
 * clavier s'est ouvert ou a grandi. Plus haute à la même largeur, le clavier se range : elle reste où elle est.
 */
export function pageMove(before: PageSize, after: PageSize): "turned" | "shorter" | null {
  if (before.width === 0) return null;
  if (after.width !== before.width) return "turned";
  return after.height < before.height ? "shorter" : null;
}
