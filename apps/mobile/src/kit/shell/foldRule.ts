/**
 * Quand la barre se replie. Elle se replie en descendant et revient dès qu'on remonte : on compte la
 * distance parcourue dans le même sens (un tremblement du doigt ne la fait pas battre). En haut de la
 * page, elle est toujours là. Mêmes seuils que la maquette ; les pages d'extension les lisent aussi.
 */
export const FOLD = { alwaysAbove: 60, foldAfter: 44, unfoldAfter: 26 } as const;

export interface FoldState {
  /** Distance parcourue dans le sens actuel, signée (vers le bas : positive). */
  run: number;
  lastY: number;
  folded: boolean;
}

export const UNFOLDED: FoldState = { run: 0, lastY: 0, folded: false };

export function nextFold(state: FoldState, y: number, bottomGap: number): FoldState {
  "worklet";
  const step = y - state.lastY;
  if (step === 0) return state;
  const run = Math.sign(step) === Math.sign(state.run) ? state.run + step : step;
  if (y < FOLD.alwaysAbove) return { run, lastY: y, folded: false };
  // Le rebond du bas de page remonte tout seul : ce n'est pas le doigt qui veut la barre.
  if (bottomGap < 1) return { run: 0, lastY: y, folded: state.folded };
  if (run > FOLD.foldAfter) return { run, lastY: y, folded: true };
  if (run < -FOLD.unfoldAfter) return { run, lastY: y, folded: false };
  return { run, lastY: y, folded: state.folded };
}
