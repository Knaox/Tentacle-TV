/**
 * Des lignes sont parties (ou revenues) AU-DESSUS de ce qu'on regarde : le titre suivant s'est lancé, et toute la file remonte
 * d'un rang. De combien la première ligne visible en a-t-elle changé ? La liste garde ces rangs en marge, et rien ne bouge
 * sous le doigt. `top` : le rang de la première ligne visible, à virgule. Au début de la file, 0 : on la voit avancer. Pur.
 */
export function leadOf(before: readonly string[], after: readonly string[], top: number): number {
  if (top < 1) return 0;
  const rank = new Map(after.map((key, index) => [key, index]));
  for (let index = Math.floor(top); index < before.length; index++) {
    const now = rank.get(before[index]);
    if (now !== undefined) return index - now;
  }
  return 0;
}
