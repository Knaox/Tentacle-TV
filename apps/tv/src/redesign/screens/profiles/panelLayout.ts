/**
 * Le partage de l'écran entre les portraits de « Qui regarde ? » : côte à
 * côte, bord à bord, celui qui est désigné prend 2,1 parts et les autres une
 * chacun ; choisi, il prend tout. Module pur : des frontières, de gauche à
 * droite, du premier bord de l'écran au dernier.
 */

export const STAGE_WIDTH = 1920;
/** La part du portrait désigné, contre une pour chaque autre. */
const LIT_SHARE = 2.1;

/** Les `count + 1` frontières : le portrait `i` va de `[i]` à `[i + 1]`. */
export function panelEdges(count: number, lit: number | null, whole: boolean): number[] {
  const share = (index: number): number => {
    if (lit === null) return 1;
    if (whole) return index === lit ? 1 : 0;
    return index === lit ? LIT_SHARE : 1;
  };
  const shares = Array.from({ length: Math.max(1, count) }, (_, index) => share(index));
  const total = shares.reduce((sum, value) => sum + value, 0);
  const edges = [0];
  for (const value of shares) edges.push(edges[edges.length - 1] + (value / total) * STAGE_WIDTH);
  edges[edges.length - 1] = STAGE_WIDTH;
  return edges;
}

/** La largeur du portrait désigné, et celle d'un autre. */
export function panelWidths(count: number): { lit: number; quiet: number } {
  if (count <= 1) return { lit: STAGE_WIDTH, quiet: STAGE_WIDTH };
  const unit = STAGE_WIDTH / (count - 1 + LIT_SHARE);
  return { lit: unit * LIT_SHARE, quiet: unit };
}
