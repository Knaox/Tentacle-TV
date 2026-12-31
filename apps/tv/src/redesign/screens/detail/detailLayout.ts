import { DETAIL_ANCHOR_TOP } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import { ROW_HEADER_HEIGHT } from "../../rows/RowHeader";

/**
 * Les cotes de la fiche, celles de l'artefact « Mue TV » (`.scene`, `.row`,
 * `.bill`) sur la scène de 1920 × 1080. PUR.
 */

/** La colonne du contenu : après la barre, jusqu'à la marge sûre. */
export const DETAIL_LEFT = TV_STAGE.contentLeft;
export const DETAIL_WIDTH = 1920 - DETAIL_LEFT - TV_STAGE.safe.x;

/** Le premier écran : l'image, et l'en-tête posé à son pied. */
export const SCENE_HEIGHT = 930;
/** Ce que l'image couvre : quatre points de moins, sous le voile. */
export const SCENE_IMAGE_HEIGHT = SCENE_HEIGHT - 4;
/** Le premier écran d'une fiche dont le générique ferme la page : il tient dessous, entier. */
export const SCENE_HEIGHT_SHORT = 560;

/** Une ligne du générique. */
export const CREDIT_LINE = 67.19;
/** La place du bloc des extras sous le générique, hors de l'image de ses vignettes : 390 en taille Normale. */
export const EXTRAS_CHROME = 157;

/** Le haut du bloc qui suit le générique, page ancrée sur lui. */
export function belowCredits(lines: number): number {
  return DETAIL_ANCHOR_TOP + creditsHeight(lines) + TV_STAGE.row.spacing;
}

export function creditsHeight(lines: number): number {
  return ROW_HEADER_HEIGHT + lines * CREDIT_LINE;
}

/** Les lignes que le générique peut prendre au-dessus d'un bloc de cette hauteur, cadre du focus compris. */
export function creditLinesAbove(blockHeight: number): number {
  const FRAME = 20;
  const room = 1080 - DETAIL_ANCHOR_TOP - ROW_HEADER_HEIGHT - TV_STAGE.row.spacing - blockHeight - FRAME;
  return Math.min(5, Math.max(1, Math.floor(room / CREDIT_LINE)));
}
