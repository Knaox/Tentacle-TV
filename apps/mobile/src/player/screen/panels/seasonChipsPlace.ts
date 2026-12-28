/** Où se pose la rangée des saisons, et ce qu'on voit d'une puce au bord. Pur. */

/** Jusqu'où faire défiler pour que la puce soit au milieu, sans dépasser les bouts de la rangée. */
export function chipOffset(chip: { x: number; width: number }, view: number, content: number): number {
  return Math.min(Math.max(0, content - view), Math.max(0, chip.x + chip.width / 2 - view / 2));
}

/** Une puce entière est pleine ; plus le bord la coupe, plus elle s'efface. `x` : sa place dans la vue. */
export function chipLight(x: number, width: number, view: number): number {
  "worklet";
  if (width <= 0 || view <= 0) return 1;
  const hidden = Math.max(0, -x) + Math.max(0, x + width - view);
  return Math.max(0, 1 - (hidden / width) * 1.5);
}
