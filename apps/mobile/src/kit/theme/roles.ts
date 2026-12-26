/**
 * LA PEAU, côté app : des couleurs prêtes. Le moteur les tire de cinq nombres ; ici, on les nomme, on les range et
 * on les mêle. Aucune conversion de teinte en TypeScript.
 */

/** Les rôles d'une palette. L'ordre est celui des palettes rangées (`pack`). */
export const ROLES = [
  // Les fonds : la page, un panneau, une image qui attend, une pièce au-dessus.
  "bg", "bg1", "bg2", "bg3",
  // Les voiles : un trait, un remplissage, un remplissage appuyé.
  "line", "fill", "fill2",
  // Les encres : le texte, le texte second, la précision.
  "ink", "ink2", "ink3",
  // La couleur vive, ce qui s'écrit dessus, et son voile.
  "key", "onKey", "soft",
  // Les états.
  "ok", "okBg", "warn", "warnBg", "bad", "badBg",
  // Le verre : transparent, celui de la barre et de la colonne, plein (transparence réduite) ; ses deux filets.
  "glass", "glassBar", "glassSolid", "rim", "rim2",
  // Sous une feuille ; et le bas d'une image, toujours sombre, même en clair.
  "scrim", "stage",
  // Ce qui s'écrit sur le dégradé des gestes principaux ; et le fond d'une note posée sur une affiche.
  "onAction", "badge",
  // L'étoile d'une note : or sur une image ou une page sombre, or plus profond sur une page claire.
  "star",
  // Le haut de la nappe (`PageBelow`), tiré des autres par `pack` : en clair le ton du film, en sombre la page elle-même.
  "lip",
] as const;

export type Role = (typeof ROLES)[number];
/** Ceux qu'une palette porte ; le dernier se déduit. */
export type PaletteRole = Exclude<Role, "lip">;

/** Une couleur sRGB : `#rrggbb` ou `#rrggbbaa`. */
export type Hex = string;
export interface Palette extends Record<PaletteRole, Hex> {
  /** Le dégradé des gestes principaux, en cinq arrêts pris le long des teintes : du thème à la couleur du film. */
  action: readonly Hex[];
}

/** Une peau : ses deux palettes. `faceOfLook` la tire de ce que rend le moteur. */
export interface SkinFace {
  /** Deux peaux du même identifiant sont la même : rien ne bouge. */
  id: string;
  dark: Palette;
  /** Absente : la peau reste sombre (une vidéo, « Qui regarde ? »). */
  light?: Palette;
}

export type SkinMode = "dark" | "light";

/** Où commencent, dans une palette rangée, les cinq arrêts du dégradé. */
export const ACTION_AT = ROLES.length;
/** Une palette rangée : ses rôles, puis les cinq arrêts. */
export const PALETTE_SIZE = ROLES.length + 5;

export const roleAt = (role: Role): number => ROLES.indexOf(role);
/** Où commence la palette d'un mode dans une peau rangée. */
export const baseOf = (mode: SkinMode): number => (mode === "light" ? PALETTE_SIZE : 0);

/** `#rrggbb[aa]` → 0xRRGGBBAA, le nombre que React Native et Reanimated lisent tous deux. */
export function toNumber(hex: Hex): number {
  const digits = hex.slice(1);
  const value = Number.parseInt(digits.length === 8 ? digits : `${digits}ff`, 16);
  return Number.isNaN(value) ? 0 : value >>> 0;
}

/**
 * La même palette, pour qui demande plus de contraste : chaque encre prend la place de celle d'au-dessus, un remplissage
 * celle du suivant, et un trait se voit franchement. Aucune couleur neuve : celles de la peau, autrement servies.
 */
export function strengthen(palette: Palette): Palette {
  return { ...palette, ink3: palette.ink2, ink2: palette.ink, fill: palette.fill2, line: `${palette.ink.slice(0, 7)}80`, rim2: `${palette.ink.slice(0, 7)}80`, glass: palette.glassSolid, glassBar: palette.glassSolid };
}

/**
 * Une peau rangée en nombres : sa palette sombre, puis la claire. Les deux voyagent ensemble : une scène reste sombre
 * dans une page claire, et passer de l'un à l'autre ne demande qu'à lire l'autre moitié.
 */
export function pack(face: SkinFace, strong = false): number[] {
  const rank = (plain: Palette, lip: Hex) => {
    const one = strong ? strengthen(plain) : plain;
    return [...ROLES.map((role) => toNumber(role === "lip" ? lip : one[role])), ...one.action.slice(0, 5).map(toNumber)];
  };
  const { dark, light = dark } = face;
  return [...rank(dark, dark.bg), ...rank(light, light === dark ? dark.bg : light.bg3)];
}
