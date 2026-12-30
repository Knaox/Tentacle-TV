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

/**
 * L'espace entre les lettres. L'artefact règle l'axe optique de la police sur le
 * corps ; la nôtre a des coupes fixes (96 pour `display`, 50 pour `displayMid`),
 * trop étroites en deçà et trop larges au-delà : ceci leur rend sa largeur
 * (mesurée à 42, 62, 72 et 116 points).
 */
export function queryTracking(size: number): number {
  const cut = size >= 70 ? 96 : 50;
  return size >= 96 ? 0 : size * 0.00079 * (cut - size);
}

export function querySize(text: string): number {
  const counted = Math.round(Math.min(MAX_SIZE, KEYBOARD_WIDTH / (text.length * 0.405 + 0.3)));
  return Math.max(MIN_SIZE, Math.min(counted, fitTitle(text, MAX_SIZE, KEYBOARD_WIDTH)));
}
