import { alpha, BRAND_SKIN, skinColors } from "../skin/skin";

/**
 * Les couleurs de la barre : TOUJOURS celles de la marque. La page prend la
 * couleur du film, la barre reste à Tentacle — elle ne lit donc pas `useSkin`.
 */
export const RAIL_COLORS = skinColors(BRAND_SKIN);

/** L'entrée de la page courante : le dégradé de la marque, à demi-force (`.nv.on`). */
export const ACTIVE_GRADIENT: string[] = [alpha("#7c3aed", 0.62), alpha("#db2777", 0.42)];
/** 100 degrés, comme l'artefact. */
export const ACTIVE_START = { x: 0, y: 0.35 } as const;
export const ACTIVE_END = { x: 1, y: 0.65 } as const;

/** Au repos, une icône nue s'efface un peu ; barre ouverte, elle est pleine. */
export const REST_OPACITY = 0.62;
/** Le voile de la page, barre ouverte (`.dim`). */
export const RAIL_VEIL = "rgba(6, 4, 10, 0.58)";
