import { TV_STAGE } from "@tentacle-tv/theme";

/**
 * Les cotes d'une grille d'affiches : la largeur de la page, et 24 entre deux
 * affiches, en largeur comme en hauteur — la place du cadre blanc. PUR.
 */

/** La colonne de contenu : après la navigation repliée, jusqu'à la marge sûre. */
export const GRID_WIDTH = 1920 - TV_STAGE.contentLeft - TV_STAGE.safe.x;
export const GRID_GAP = 24;

/** La largeur d'une affiche pour `columns` colonnes. */
export function posterWidth(columns: number): number {
  return Math.floor((GRID_WIDTH - GRID_GAP * (columns - 1)) / columns);
}

/** La hauteur d'une ligne, fixe : celle de l'affiche. */
export function lineHeight(width: number): number {
  return Math.round(width * 1.5);
}

/** D'une ligne à la suivante. */
export function lineStride(width: number): number {
  return lineHeight(width) + GRID_GAP;
}
