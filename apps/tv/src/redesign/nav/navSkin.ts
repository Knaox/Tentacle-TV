import { alpha, type SkinColors } from "../skin/skin";

/**
 * Les couleurs de la barre : TOUJOURS celles du thème. La page prend la couleur
 * du film, la barre reste à Tentacle — elle pose sa propre peau (`NavRail`,
 * `SkinProvider`), et ce qui se dessine dedans la lit (`useSkin`).
 */

/** L'entrée de la page courante : le dégradé du thème, à demi-force (`.nv.on`). */
export const activeGradient = (skin: SkinColors): string[] => [alpha(skin.brand[0], 0.62), alpha(skin.brand[1], 0.42)];
/** 100 degrés, comme l'artefact : presque de gauche à droite. */
export const ACTIVE_ANGLE = 100;

/** Au repos, une icône nue s'efface un peu ; barre ouverte, elle est pleine. */
export const REST_OPACITY = 0.62;
/** Le voile de la page, barre ouverte (`.dim`). */
export const RAIL_VEIL = "rgba(6, 4, 10, 0.58)";
