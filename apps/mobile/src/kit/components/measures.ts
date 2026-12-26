/** Les règles de mesure des pièces : PUR, joué par les essais sans React Native. */

export interface GridSpec {
  /** Colonnes du téléphone. */
  columns?: number;
  /** La largeur minimale d'une case sur tablette : elle en met autant qu'il en tient. */
  min?: number;
  gap?: number;
  rowGap?: number;
}

export interface GridLayout {
  columns: number;
  /** La largeur d'une case, au point près : une image se demande à cette taille. */
  cell: number;
  gap: number;
  rowGap: number;
}

/** Le partage de la largeur. PUR. */
export function layoutGrid(width: number, pad: boolean, { columns = 3, min = 124, gap, rowGap }: GridSpec = {}): GridLayout {
  const space = gap ?? (pad ? 14 : 10);
  const count = pad ? Math.max(columns, Math.floor((width + space) / (min + space))) : columns;
  // Un cheveu de moins : trois tiers arrondis au-dessus ne tiennent pas sur une ligne.
  const cell = Math.floor(((width - space * (count - 1)) / count) * 100) / 100;
  return { columns: count, cell: Math.max(0, cell), gap: space, rowGap: rowGap ?? space + (pad ? 2 : 0) };
}

/** La valeur d'un curseur la plus proche sur l'échelle. */
export function snap(raw: number, min: number, max: number, step: number): number {
  "worklet";
  const held = Math.min(max, Math.max(min, raw));
  if (step <= 0) return held;
  return Math.min(max, min + Math.round((held - min) / step) * step);
}

/** La taille d'un logo dans sa boîte : la plus grande qui tient. `null` : une image sans dimensions. */
export function logoSize(natural: { width: number; height: number }, box: { width: number; height: number }) {
  if (!(natural.width > 0 && natural.height > 0)) return null;
  const scale = Math.min(box.width / natural.width, box.height / natural.height);
  return { width: Math.round(natural.width * scale), height: Math.round(natural.height * scale) };
}
