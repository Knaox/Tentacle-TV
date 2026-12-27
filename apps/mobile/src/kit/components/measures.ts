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
 * LE VERRE CLAIR S'ADAPTE. Le verre d'Apple n'éclaircit presque pas ce qui passe dessous : sur des affiches noires, une barre
 * claire vire au gris et ses mots sombres y disparaissent. En clair, la peau y pose donc sa teinte, d'autant plus épaisse que
 * le fond est sombre : juste assez pour qu'un mot à l'encre y garde 4,5 de contraste, même sur la pastille de l'onglet allumé.
 * `least` : la clarté qu'il lui faut ; `tint` : la moins claire des teintes de nos vingt-six peaux ; `floor` : un soupçon,
 * toujours. Le module `glass-sense` mesure le fond et applique `coverOver` ; `gallery/lightRules.test.ts` la tient.
 */
export const GLASS_RULE = { tint: [226, 234, 230], least: 0.29, floor: 0.12 } as const;
const linear = (value: number) => (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
const WEIGHTS = [0.2126, 0.7152, 0.0722] as const;
/** La part de teinte à poser sur cette couleur (0 à 255 par canal). La même que `GlassRule.cover`, en Swift. */
export function coverOver(color: readonly [number, number, number]): number {
  const bright = (cover: number) => WEIGHTS.reduce((sum, weight, i) => sum + weight * linear((color[i] + (GLASS_RULE.tint[i] - color[i]) * cover) / 255), 0);
  if (bright(GLASS_RULE.floor) >= GLASS_RULE.least) return GLASS_RULE.floor;
  let [low, high]: [number, number] = [GLASS_RULE.floor, 1];
  for (let step = 0; step < 7; step++) {
    const middle = (low + high) / 2;
    if (bright(middle) >= GLASS_RULE.least) high = middle; else low = middle;
  }
  return high;
}
/**
 * La pastille de l'onglet allumé, en clair : un peu plus de teinte sous elle seule, pour que son icône en couleur s'y voie
 * (3 de contraste) même sur du noir. Le reste de la barre garde sa transparence.
 */
export const LIT_PILL = 0.6;
/** Sans mesure (une app sans le module) : l'épaisseur qui tient partout. */
export const GLASS_DOUBT = 0.8;
/** La colonne d'iPad, posée à la fois sur l'image et sur la page : un seul ton de haut en bas, elle ne s'adapte pas. */
export const GLASS_TALL = 0.85;
/**
 * Une feuille, un menu : on y LIT des lignes entières, notes comprises. Plus de matière qu'une barre, et un seul ton tant
 * qu'elle est là : ce qui passe derrière se devine, il ne se lit pas à travers.
 */
export const GLASS_SHEET = { dark: 0.36, light: 0.4 } as const;
/** Un menu : quelques mots courts, tous à l'encre pleine. Il laisse voir davantage. */
export const GLASS_MENU = { dark: 0.24, light: 0.26 } as const;
export type GlassWeight = "control" | "bar" | "tall" | "sheet" | "menu";

/** Ce que `glassSolid` couvre déjà à lui seul. */
export const SOLID_COVER = 0.96;
