import { fitTitle } from "../../text/fitTitle";
import { KEYBOARD_WIDTH } from "./searchViewModel";

/**
 * Le corps de la requête : elle prend la largeur de la colonne, 116 au plus, et
 * rapetisse à mesure qu'on tape (`fit(q, 116, 430)` de l'artefact, qui compte
 * les lettres). Une requête aux lettres larges, elle, se mesure : elle ne
 * déborde jamais. En deçà de 44, on ne lit plus à trois mètres : le début se
 * coupe.
 */
const MAX_SIZE = 116;
const MIN_SIZE = 44;

export function querySize(text: string): number {
  const counted = Math.round(Math.min(MAX_SIZE, KEYBOARD_WIDTH / (text.length * 0.405 + 0.3)));
  return Math.max(MIN_SIZE, Math.min(counted, fitTitle(text, MAX_SIZE, KEYBOARD_WIDTH)));
}
