import { cutOf, fitTitle as layOut, textWidth } from "./titleFit";
import { titleLetters } from "./titleLetters";

/**
 * La taille d'un titre géant sur UNE ligne : la plus grande qui tient dans
 * `width`, sans dépasser `max`. Calculée de la largeur des lettres de la
 * police (`titleMetrics.generated`), sans mesure à l'écran.
 */
export function fitTitle(title: string, max: number, width: number): number {
  const letters = titleLetters(title).trim();
  if (!letters) return max;
  let size = max;
  // Le dessin dépend du corps, et le corps du dessin : deux tours les accordent.
  for (let i = 0; i < 2; i++) size = Math.min(max, (width * 0.985) / textWidth(letters, cutOf(size)));
  return Math.max(1, Math.floor(size));
}

/** Le titre sur plusieurs lignes équilibrées, sans couper un mot : `DisplayTitle` s'en sert. */
export function fitTitleLines(title: string, max: number, width: number, lines: number, steady = false) {
  return layOut(title, { width, max, min: Math.min(max, 62), lines, hardLines: Math.max(lines, 3), floor: 38, steady });
}
