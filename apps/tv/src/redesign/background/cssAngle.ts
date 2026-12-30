/**
 * La direction d'un dégradé CSS (`linear-gradient(112deg, …)`) en points de
 * départ et d'arrivée de `react-native-linear-gradient`, pour une boîte de
 * `width` × `height` : le dégradé d'une pilule large n'a pas celui d'un carré.
 */
export interface GradientLine {
  start: { x: number; y: number };
  end: { x: number; y: number };
}

export function cssAngle(degrees: number, width: number, height: number): GradientLine {
  const rad = (degrees * Math.PI) / 180;
  const [dx, dy] = [Math.sin(rad), -Math.cos(rad)];
  // La ligne du dégradé va jusqu'aux perpendiculaires qui touchent les coins (CSS Images 3).
  const half = (Math.abs(width * dx) + Math.abs(height * dy)) / 2;
  const [x, y] = [(dx * half) / width, (dy * half) / height];
  return { start: { x: 0.5 - x, y: 0.5 - y }, end: { x: 0.5 + x, y: 0.5 + y } };
}
