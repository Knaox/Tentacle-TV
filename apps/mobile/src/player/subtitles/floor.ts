/** La marge sous la dernière ligne, que mpv compte sur la hauteur de l'image (`sub-margin-y`, 34 pour 720). */
const MARGIN = 34 / 720;

interface Size { width: number; height: number }

/**
 * Où mpv pose ses sous-titres (`sub-pos` : 100 est leur place, moins les remonte, en part de la hauteur de l'IMAGE) pour que
 * leur dernière ligne reste à `floor` points du bas de l'écran. Une image qui s'arrête plus haut que les commandes ne bouge
 * rien, et la place choisie dans les réglages reste la plus basse permise.
 */
export function positionAbove(floor: number, chosen: number, screen: Size, picture: Size | null): number {
  if (floor <= 0 || !picture || picture.width <= 0 || picture.height <= 0) return chosen;
  const tall = picture.height * Math.min(screen.width / picture.width, screen.height / picture.height);
  const raise = floor - (screen.height - tall) / 2 - tall * MARGIN;
  return raise <= 0 ? chosen : Math.min(chosen, Math.round(100 - (raise / tall) * 100));
}
