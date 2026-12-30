/**
 * L'agrandissement du focus, choisi par le suffixe du fichier : RIEN NE
 * GROSSIT sur Android TV, le blanc dit seul où l'on est (celui-ci) ; l'Apple
 * TV garde le geste de tvOS (`focusScale.ios.ts`).
 */
export const FOCUS_SCALES = false;

/** L'échelle d'un élément focalisé : `amount` sur Apple TV, 1 ailleurs. */
export const focusScale = (_amount: number): number => 1;
