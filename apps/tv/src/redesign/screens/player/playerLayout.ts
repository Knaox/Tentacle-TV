import { TV_STAGE } from "@tentacle-tv/theme";

/**
 * Les cotes de l'habillage du lecteur, sur la scène de 1920 × 1080 : la même
 * grille pour l'habillage, le défilement et la bande-annonce — la barre ne
 * saute pas quand on passe de l'un à l'autre. De bas en haut : une rangée de
 * commandes, les durées, la barre, le titre ; et UN coin, en bas à droite, où
 * tient tout ce que le lecteur propose.
 */

const STAGE_HEIGHT = 1080;

/** Les marges de l'habillage, à gauche et à droite. */
export const PLAYER_EDGE = TV_STAGE.safe.x;
export const TIMELINE_WIDTH = 1920 - 2 * PLAYER_EDGE;

/** La rangée de commandes, tout en bas. */
export const CONTROLS_HEIGHT = 72;
export const CONTROLS_TOP = STAGE_HEIGHT - 62 - CONTROLS_HEIGHT;

/** La barre, centrée dans sa rangée, et la ligne des durées dessous. */
export const BAR_ROW = 44;
export const CLOCK_ROW = 36;
/** La frise entière : la barre et ses durées. */
export const TIMELINE_ROW = BAR_ROW + CLOCK_ROW;
export const TIMELINE_TOP = CONTROLS_TOP - 20 - TIMELINE_ROW;

/** Le bas du titre, et de l'heure de fin en face. */
export const TITLE_BOTTOM = TIMELINE_TOP - 18;

/** Le coin : ce que le lecteur propose, à cette distance des deux bords. */
export const CORNER = { right: PLAYER_EDGE, bottom: 96 } as const;
/** La hauteur d'un bouton du coin, et l'écart entre deux propositions empilées. */
export const CORNER_BUTTON = 76;
export const CORNER_GAP = 20;
/** Ce que le coin monte quand l'habillage est là : au-dessus de l'heure de fin. */
export const CORNER_RAISE = STAGE_HEIGHT - CORNER.bottom - (TITLE_BOTTOM - 40 - CORNER_GAP);
