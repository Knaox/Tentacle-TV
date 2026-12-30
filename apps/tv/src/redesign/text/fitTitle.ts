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

/** Une ligne de plus ne gagne que si elle grandit le titre d'un vingtième (`titleFit`) : rapetissé de peu, il ne la prenait pas. */
const STEADY_ROOM = 0.95;

/**
 * Le titre sur plusieurs lignes équilibrées, sans couper un mot : `DisplayTitle` s'en sert. `steady` : le corps d'abord,
 * comme le titre d'une page dans l'artefact — une ligne de plus dès qu'il faudrait rapetisser.
 */
export function fitTitleLines(title: string, max: number, width: number, lines: number, steady = false) {
  const lay = (room: number) => layOut(title, { width: room, max, min: Math.min(max, 62), lines, hardLines: Math.max(lines, 3), floor: 38 });
  const fitted = lay(width);
  if (!steady || fitted.size >= max) return fitted;
  const taller = lay(width * STEADY_ROOM);
  return taller.size > fitted.size ? taller : fitted;
}
