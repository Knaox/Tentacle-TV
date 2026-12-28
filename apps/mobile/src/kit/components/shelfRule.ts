/** Combien de fiches de reprise tiennent dans l'écran, et de quelle largeur. Pur. */

/** La part de la fiche suivante qui dépasse : assez pour dire « il y en a d'autres », trop peu pour paraître coupée par erreur. */
export const PEEK = 0.3;

/**
 * La largeur d'une fiche, la plus proche de `target`, pour que l'écran en montre un compte rond et un bout de la suivante.
 * `room` : du bord gauche de la première fiche au bord droit de l'écran.
 */
export function shelfCard(room: number, gap: number, target: number): number {
  const wide = (whole: number) => (room - whole * gap) / (whole + PEEK);
  let best = wide(1);
  for (let whole = 2; whole <= 8; whole += 1) if (Math.abs(wide(whole) - target) < Math.abs(best - target)) best = wide(whole);
  return Math.floor(best);
}
