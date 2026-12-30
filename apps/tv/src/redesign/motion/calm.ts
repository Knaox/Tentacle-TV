import { useReducedMotion } from "react-native-reanimated";

/**
 * Le LANCEMENT SOBRE (tv-core `boot/launchGuard`) : le lancement d'avant est tombé, celui-ci se passe de ce qui coûte au
 * serveur de rendu — l'ouverture animée, la dérive de l'image, la bande-annonce derrière la scène, les fondus plein
 * écran. L'app le dit UNE fois, avant son premier rendu ; les vues le lisent, sans rien savoir du stockage.
 */
let sober = false;

/** Réservé au démarrage (`redesignWiring/boot/launchGuard`), avant que rien ne se monte. */
export function setSoberLaunch(value: boolean): void {
  sober = value;
}

export const isSoberLaunch = (): boolean => sober;

/** Rien ne bouge plein écran : « Réduire les animations » est demandé à l'appareil, ou le lancement est sobre. */
export function useCalm(): boolean {
  const reduced = useReducedMotion();
  return reduced || sober;
}
