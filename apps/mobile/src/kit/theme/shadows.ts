import type { SkinMode } from "./roles";

/**
 * LES OMBRES. Sur une page claire, une ombre noire salit : elle est à l'encre de la peau d'office, large et légère. En
 * sombre, celles de la maquette. Une ombre dit seulement « ceci flotte » : ce qui est posé dans la page n'en a pas.
 */
type Shadows = Record<SkinMode, string>;

/** La bille d'un interrupteur. */
export const BALL_SHADOW: Shadows = { dark: "0px 2px 6px 0px rgba(0, 0, 0, 0.35)", light: "0px 1px 4px 0px rgba(36, 29, 51, 0.28)" };
/** Celle d'un curseur, plus grande : on la tient. */
export const THUMB_SHADOW: Shadows = { dark: "0px 2px 10px 0px rgba(0, 0, 0, 0.4)", light: "0px 2px 8px 0px rgba(36, 29, 51, 0.26)" };
/** Une pièce de verre qui flotte sur la page : la barre du bas, le mini-lecteur, un avis. */
export const FLOAT_SHADOW: Shadows = { dark: "0px 12px 34px -14px rgba(0, 0, 0, 0.55)", light: "0px 10px 28px -10px rgba(36, 29, 51, 0.24)" };
/** La colonne de la tablette. */
export const COLUMN_SHADOW: Shadows = { dark: "0px 24px 60px -24px rgba(0, 0, 0, 0.7)", light: "0px 16px 44px -16px rgba(36, 29, 51, 0.22)" };
/** Une feuille, tirée du bas. */
export const SHEET_SHADOW: Shadows = { dark: "0px -20px 60px -20px rgba(0, 0, 0, 0.6)", light: "0px -14px 48px -14px rgba(36, 29, 51, 0.3)" };
