/** LES NOMS DES BIBLIOTHÈQUES sur une ligne : leur corps, leur place, et où la ligne s'arrête pour chacun. PUR. */
import { cutOf, fitTitle, textWidth, type TitleCut } from "../../kit/text/titleFit";

export interface PlacedName {
  size: number;
  cut: TitleCut;
  /** Un nom long tient sur deux lignes, dans la hauteur d'une. */
  lines: string[];
  x: number;
  /** La place qu'il prend, coupé s'il le faut. */
  width: number;
}

export interface NameLine {
  names: PlacedName[];
  /** Où défile la ligne quand ce nom est choisi. */
  rests: number[];
}

/** À l'échelle de la maquette : le corps d'un nom, le plus petit d'un nom seul sur sa ligne, celui de deux lignes. */
export const NAME = { size: 46, single: 36, double: 26, floor: 19, gap: 20 } as const;
/** Ce qu'on laisse voir du voisin : la ligne dit d'elle-même qu'elle continue. */
const PEEK = 34;

/** `room` : la largeur entre les marges. */
export function layoutNames(labels: readonly string[], room: number, unit: number): NameLine {
  const most = labels.length < 2 ? room : room - PEEK - NAME.gap;
  let x = 0;
  const names = labels.map((label) => {
    const one = fitTitle(label, { width: most, max: NAME.size * unit, min: NAME.single * unit, lines: 1, hardLines: 1, floor: NAME.floor * unit });
    const fitted = one.size >= NAME.single * unit && !one.broken ? one
      : fitTitle(label, { width: most, max: NAME.double * unit, min: NAME.floor * unit, lines: 2, hardLines: 2, floor: NAME.floor * unit });
    // Un cheveu de plus que les lettres : l'arrondi ne coupe pas la dernière.
    const wide = Math.max(...fitted.lines.map((line) => textWidth(line, cutOf(fitted.size)))) * fitted.size * 1.02 + 1;
    const name = { size: fitted.size, cut: fitted.cut, lines: fitted.lines, x, width: Math.min(most, wide) };
    x += name.width + NAME.gap;
    return name;
  });
  const end = Math.max(0, x - NAME.gap - room);
  // Le choisi se pose à gauche, le bout du précédent dans la marge ; la ligne ne dépasse jamais sa fin.
  const rests = names.map((name, i) => Math.min(end, Math.max(0, name.x - (i > 0 ? PEEK : 0))));
  return { names, rests };
}
