/** La taille de l'en-tête. Pur : la géométrie et ses essais la lisent sans React Native. */
/** L'en-tête d'un onglet, sur téléphone : le commutateur, puis ses boutons. */
export const HEADER = { gap: 4, height: 42, foot: 10 } as const;

export function headerFootprint(safeTop: number, pad: boolean): number {
  return pad ? Math.max(safeTop, 16) + 8 : Math.max(safeTop, 14) + HEADER.gap + HEADER.height + HEADER.foot;
}
