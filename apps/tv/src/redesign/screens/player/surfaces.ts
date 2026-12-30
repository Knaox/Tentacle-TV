import { skinColors } from "@tentacle-tv/theme";
import { RENDER } from "../../render/renderProfile";
import { alpha, GRAPHITE_SKIN } from "../../skin/skin";

/**
 * La peau du lecteur : du graphite, pour ne pas teinter le film. Fixe — les
 * vues d'ici la lisent directement ; les briques partagées la reçoivent du
 * `SkinProvider` que pose `PlayerChromeView`.
 */
export const PLAYER_SKIN = GRAPHITE_SKIN;
export const PLAYER = skinColors(GRAPHITE_SKIN);

/** Ce que l'on voit autour du film quand il recule sous un volet (Apple TV). */
export const FILM_GROUND = RENDER.travel ? PLAYER.bg : "#000";

/** Le noir du lecteur à l'alpha voulu : le voile du bas, celui de l'ouverture. */
export const shade = (a: number) => alpha("#08080A", a);

/** Le voile du bas, sous la barre et les commandes : le même dans l'habillage
 *  et dans le défilement, pour que l'image ne change pas de l'un à l'autre. */
export const BOTTOM_SHADE = {
  height: 562,
  colors: [shade(0), shade(0.66), shade(0.94)],
  locations: [0, 0.5, 0.96],
};

/** Un bouton ou un message posé à même l'image. */
export const FLOATING = "rgba(24, 24, 28, 0.86)";

/** Les fonds d'un verre DESSINÉ qui flotte sur l'image : dense pour ce qu'on
 *  lit longtemps, voilé pour ce qui ne fait que passer. */
export const DENSE_BASE = "rgba(10, 10, 14, 0.84)";
export const SOFT_BASE = "rgba(10, 10, 14, 0.5)";
