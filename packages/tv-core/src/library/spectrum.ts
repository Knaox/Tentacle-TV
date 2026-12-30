/**
 * LE SPECTRE d'une bibliothèque rangée par couleur : une barre par titre, dans
 * l'ordre du mur, et celle du titre visé plus haute que les autres (artefact
 * « Mue TV », `.spec`). Une grande bibliothèque n'a pas la place d'une barre
 * par titre : chacune en couvre alors plusieurs, à parts égales. Module pur.
 */

/** Les cotes : la bande, l'écart entre deux barres, la plus étroite qui se voie encore d'un canapé. */
export const SPECTRUM = { width: 1656, height: 64, rest: 26, gap: 4, radius: 5, narrowest: 6 } as const;

/** En dessous de tant de titres, il n'y a pas d'arc-en-ciel à montrer (règle du moteur, `ribbon.rs`). */
export const SPECTRUM_FEWEST = 5;

/** Le nombre de barres pour `count` titres ; 0 : pas de spectre. */
export function spectrumBars(count: number, width: number = SPECTRUM.width): number {
  if (count < SPECTRUM_FEWEST) return 0;
  return Math.min(count, Math.floor((width + SPECTRUM.gap) / (SPECTRUM.narrowest + SPECTRUM.gap)));
}

/** La barre du titre `index`. */
export function spectrumBarOf(index: number, count: number, bars: number): number {
  if (bars <= 0 || count <= 0) return -1;
  return Math.min(bars - 1, Math.max(0, Math.floor((index * bars) / count)));
}

/** Le titre dont une barre prend la couleur : celui du milieu de sa part. */
export function spectrumTitleOf(bar: number, count: number, bars: number): number {
  const from = Math.ceil((bar * count) / bars);
  const to = Math.ceil(((bar + 1) * count) / bars) - 1;
  return Math.min(count - 1, Math.max(0, Math.floor((from + Math.max(from, to)) / 2)));
}
