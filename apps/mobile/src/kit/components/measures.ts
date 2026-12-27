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

/**
 * Une pièce éteinte : ce qui reste de chaque morceau. Tenu par `gallery/lightRules.test.ts` sur toutes les peaux, en clair,
 * en sombre et sur une image : un texte éteint garde 4,5:1.
 */
export const OFF = {
  /** Un texte ou une icône à l'encre. */
  text: 0.66,
  /** Ce qui n'est qu'un dessin : un interrupteur, un curseur, des étoiles. */
  mark: 0.55,
  /** Le dégradé du geste principal : un lavis, où l'on reconnaît encore ses couleurs. Son libellé passe à l'encre. */
  wash: 0.24,
  /** Le fond d'un bouton courant : la moitié, sinon il se confond avec un bouton qui marche. */
  fill: 0.5,
  /** Le bouton blanc d'un lecteur, posé sur une vidéo. */
  white: 0.76,
} as const;

/**
 * LE VERRE CLAIR SE LIT SUR TOUT. Le verre d'Apple n'éclaircit presque pas ce qui passe dessous : sur des affiches noires,
 * une barre claire virait au gris et ses mots sombres y disparaissaient. En clair, la peau y pose donc assez de sa teinte
 * pour qu'un mot garde 4,5 de contraste sur du noir pur, et pas davantage : la couleur du dessous passe encore. Les nombres
 * sont les plus légers qui tiennent sur nos vingt-six peaux (`gallery/lightRules.test.ts`).
 */
export const GLASS_TINT = {
  /** Un bouton, une puce, un avis, un champ : des mots à l'encre. */
  control: 0.7,
  /** La barre du bas : un mot sur la pastille de l'onglet allumé, une icône en couleur. */
  bar: 0.8,
  /** La colonne, posée à la fois sur l'image et sur la page : en plus, un seul ton de haut en bas. */
  tall: 0.85,
} as const;
export type GlassWeight = keyof typeof GLASS_TINT;

/** Ce que `glassSolid` couvre déjà à lui seul. */
export const SOLID_COVER = 0.96;
