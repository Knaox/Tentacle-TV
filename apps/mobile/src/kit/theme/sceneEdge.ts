/**
 * CE QUI EST SOUS L'HEURE. Une page qui s'ouvre sur une image porte l'heure en blanc ; quand la page claire passe dessous, il
 * la faut à l'encre. La bascule se fait quand le bord de la nappe atteint le milieu de la barre d'état, et ne revient
 * qu'un peu plus loin : un doigt posé juste là ne la fait pas clignoter. Module PUR.
 */

/** Pas d'image en haut de la page. */
export const NO_SCENE = -1;
/** Ce qu'il faut dépasser pour revenir, en points. */
const HOLD = 10;

export type StatusInk = "light" | "dark";

/**
 * `edge` : où commence la page, dans son contenu (`PageBelow` le mesure) ; `scrollY` : son défilement ; `middle` : le milieu
 * de la barre d'état, en points depuis le haut de l'écran ; `was` : l'encre du moment.
 */
export function statusInkAt(edge: number, scrollY: number, middle: number, was: StatusInk): StatusInk {
  "worklet";
  if (edge === NO_SCENE) return "dark";
  // Où est le bord, compté depuis le milieu de l'heure : positif, l'image est encore dessous.
  const left = edge - scrollY - middle;
  if (was === "light") return left < 0 ? "dark" : "light";
  return left > HOLD ? "light" : "dark";
}
