/** LES NOMS DES BIBLIOTHÈQUES sur une ligne : leur corps, leur place, et où la ligne s'arrête pour chacun. PUR. */
import { cutOf, textWidth, type TitleCut } from "../../kit/text/titleFit";

export interface PlacedName {
  size: number;
  cut: TitleCut;
  x: number;
  /** La place qu'il prend, coupé s'il le faut. */
  width: number;
}

export interface NameLine {
  names: PlacedName[];
  /** Où défile la ligne quand ce nom est choisi. */
  rests: number[];
}

/** Le corps d'un nom, à l'échelle de la maquette ; un nom très long rapetisse jusqu'au second. */
export const NAME = { size: 46, least: 27, gap: 20 } as const;
/** Ce qu'on laisse voir du voisin : la ligne dit d'elle-même qu'elle continue. */
const PEEK = 34;

/** `room` : la largeur entre les marges. */
export function layoutNames(labels: readonly string[], room: number, unit: number): NameLine {
  const alone = labels.length < 2;
  const most = alone ? room : room - PEEK - NAME.gap;
  const wanted = NAME.size * unit;
  let x = 0;
  const names = labels.map((label) => {
    // Un cheveu de plus que les lettres : l'arrondi ne coupe pas la dernière.
    const at = (size: number) => textWidth(label, cutOf(size)) * size * 1.02 + 1;
    let size = wanted;
    while (size > NAME.least && at(size) > most) size -= 1;
    const width = Math.min(most, at(size));
    const name = { size, cut: cutOf(size), x, width };
    x += width + NAME.gap;
    return name;
  });
  const end = Math.max(0, x - NAME.gap - room);
  // Le choisi se pose à gauche, le bout du précédent dans la marge ; la ligne ne dépasse jamais sa fin.
  const rests = names.map((name, i) => Math.min(end, Math.max(0, name.x - (i > 0 ? PEEK : 0))));
  return { names, rests };
}
