import { withAlpha } from "../utils/color";
import { oklch, oklchRamp, toOklch, type Oklch } from "./oklch";

/**
 * LA PEAU : cinq nombres, toutes les couleurs. Celles de `.skin` dans
 * l'artefact « Mue TV » (`css/tv.css`), comme au bureau : le fond prend la
 * teinte de l'œuvre à une clarté fixe, l'encre reste presque blanche, et la
 * couleur vive (`key`) dit ce qui est posé, retenu, activé. Les clartés sont
 * fixes : le contraste du texte est le même quel que soit le film
 * (`skin.test.ts`).
 *
 * Trois règles : BLANC = le focus ; le DÉGRADÉ violet → rose = lire et
 * mesurer ; la COULEUR DU FILM = le décor. PUR.
 */
export interface Skin {
  /** Teinte du fond, en degrés OKLCH. */
  hue: number;
  /** Chroma du fond : 0 (gris) à 0,09. */
  chroma: number;
  keyHue: number;
  keyChroma: number;
  /** Clarté de la couleur vive : 0,67 à 0,93. */
  keyLight: number;
}

export interface SkinColors {
  /** Le fond de la page, puis trois surfaces de plus en plus claires. */
  bg: string;
  bg1: string;
  /** Le voile posé sur le verre : la barre, un volet. */
  pane: string;
  bg2: string;
  bg3: string;
  /** La page sous le voile d'un volet : l'aplat qui tient lieu de verre pendant qu'il glisse. */
  shaded: string;
  /** Un trait, un remplissage léger, un remplissage appuyé (boutons au repos). */
  line: string;
  fill: string;
  fill2: string;
  /** Le texte : premier plan, courant, en retrait. */
  ink: string;
  ink2: string;
  ink3: string;
  /** La couleur vive, ce qui s'écrit dessus, et son voile. */
  key: string;
  onKey: string;
  soft: string;
  /** Le dégradé de la lecture, du thème à la couleur vive assombrie : ses deux bouts ; `playStops` : ses arrêts
   *  réguliers, calculés en OKLCH (un mélange en RVB ternirait le rose). */
  play: [string, string];
  playStops: string[];
  /** Les deux couleurs du thème porté (violet et rose pour « Encre ») : l'entrée courante de la barre. */
  brand: [string, string];
}

/**
 * Le premier thème, « Encre » : la peau d'office. Dans une vue, `BRAND_SKIN` et
 * `NEUTRAL_SKIN` sont des REPÈRES — « le thème du profil », « le même à
 * demi-voix » — que le fournisseur résout (`themes.ts`, `wornSkin`).
 */
export const BRAND_SKIN: Skin = { hue: 298, chroma: 0.068, keyHue: 330, keyChroma: 0.15, keyLight: 0.77 };

/** Les pages calmes (pannes, démarrage) : la marque à demi-voix. */
export const NEUTRAL_SKIN: Skin = {
  hue: BRAND_SKIN.hue,
  chroma: BRAND_SKIN.chroma * 0.55,
  keyHue: BRAND_SKIN.keyHue,
  keyChroma: BRAND_SKIN.keyChroma * 0.88,
  keyLight: Math.min(0.93, BRAND_SKIN.keyLight + 0.02),
};

/** Le lecteur : du graphite, pour ne pas teinter le film. */
export const GRAPHITE_SKIN: Skin = { hue: 285, chroma: 0.006, keyHue: 330, keyChroma: 0.15, keyLight: 0.8 };

const BRAND: [string, string] = ["#7c3aed", "#db2777"];

/** D'où part le dégradé de lecture, en NOMBRES : un thème peut sortir du sRGB, et le milieu du dégradé avec lui. */
const startOf = (lead: Skin): Oklch =>
  lead === BRAND_SKIN ? toOklch(BRAND[0]) : { l: 0.5, c: Math.min(0.2, lead.chroma * 2.6), h: lead.hue };

/** Les deux couleurs d'un thème : le violet et le rose de la marque pour « Encre », les siennes pour un autre. */
function brandOf(lead: Skin): [string, string] {
  if (lead === BRAND_SKIN) return BRAND;
  const { l, c, h } = startOf(lead);
  return [oklch(l, c, h), oklch(0.54, lead.keyChroma, lead.keyHue)];
}

/** `color` (`#rrggbb` ou `rgb(a)`) à l'opacité `a`. */
export function alpha(color: string, a: number): string {
  if (color.startsWith("#")) return withAlpha(color, a, color);
  const parts = /^rgba?\(([^)]+)\)$/.exec(color)?.[1].split(",").map((part) => part.trim());
  return parts && parts.length >= 3 ? `rgba(${parts[0]}, ${parts[1]}, ${parts[2]}, ${a})` : color;
}

/** Neuf arrêts : à six valeurs près par canal de ce que dessine un navigateur ; trois en manquaient trente-six. */
const PLAY_STOPS = 9;

function compute({ hue, chroma, keyHue, keyChroma, keyLight }: Skin, lead: Skin): SkinColors {
  const veil = oklch(0.94, 0.03, hue);
  const key = oklch(keyLight, keyChroma, keyHue);
  const brand = brandOf(lead);
  const playStops = oklchRamp(startOf(lead), { l: Math.min(0.56, keyLight - 0.14), c: keyChroma, h: keyHue }, PLAY_STOPS);
  return {
    bg: oklch(0.188, chroma * 0.98, hue),
    bg1: oklch(0.228, chroma * 1.02, hue),
    pane: oklch(0.24, chroma * 0.95, hue),
    bg2: oklch(0.276, chroma * 1.05, hue),
    bg3: oklch(0.33, chroma * 1.1, hue),
    shaded: oklch(0.1425, chroma * 0.425, hue),
    line: alpha(veil, 0.13),
    fill: alpha(veil, 0.08),
    fill2: alpha(veil, 0.16),
    ink: oklch(0.975, 0.012, hue),
    ink2: oklch(0.86, 0.025, hue),
    ink3: oklch(0.735, 0.035, hue),
    key,
    onKey: oklch(0.2, 0.05, keyHue),
    soft: alpha(key, 0.17),
    play: [brand[0], playStops[PLAY_STOPS - 1]],
    playStops,
    brand,
  };
}

const known = new Map<string, SkinColors>();
const KNOWN_MAX = 200;

const idOf = (skin: Skin): string => `${skin.hue}|${skin.chroma}|${skin.keyHue}|${skin.keyChroma}|${skin.keyLight}`;

/**
 * Les couleurs d'une peau ; la même peau rend le MÊME objet (rien ne se
 * redessine pour rien). `lead` : le thème d'où part le dégradé de lecture —
 * celui du profil, même sur la page d'un film (`wornSkin`).
 */
export function skinColors(skin: Skin, lead: Skin = BRAND_SKIN): SkinColors {
  const id = `${idOf(skin)}|${lead === BRAND_SKIN ? "" : idOf(lead)}`;
  const found = known.get(id);
  if (found) return found;
  const colors = compute(skin, lead);
  if (known.size >= KNOWN_MAX) known.delete(known.keys().next().value as string);
  known.set(id, colors);
  return colors;
}

/** Sur le blanc du focus : l'encre, et le texte en retrait. */
export const FOCUS_INK = "#141018";
export const FOCUS_INK_SOFT = "#4b4553";
/** Le focus. */
export const FOCUS_WHITE = "#ffffff";
/** Le voile d'une surimpression, sous un volet. */
export const OVERLAY_VEIL = "rgba(6, 4, 10, 0.6)";
/** Un geste qui efface (« Déjumeler », « Supprimer »). */
export const DANGER_INK = oklch(0.8, 0.12, 25);
