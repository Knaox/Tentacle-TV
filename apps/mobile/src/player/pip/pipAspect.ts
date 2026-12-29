/**
 * Le format de la petite fenêtre d'Android : celui de l'image, borné à ce que le système accepte (entre 1:2,39 et 2,39:1, sinon
 * `IllegalArgumentException`) ; 16:9 tant que l'image est inconnue. Quand elle s'ouvre, c'est au moteur (`screen.pictureInPicture`).
 */
export function pipAspect(width?: number, height?: number): { width: number; height: number } {
  if (!width || !height || width <= 0 || height <= 0) return { width: 16, height: 9 };
  const max = 2.39;
  const ratio = width / height;
  if (ratio > max) return { width: 239, height: 100 };
  if (ratio < 1 / max) return { width: 100, height: 239 };
  return { width: Math.round(width), height: Math.round(height) };
}
