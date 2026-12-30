import { TV_STAGE } from "@tentacle-tv/theme";
import { RAIL_SHOW_ALL_KEY, libraryIdOf, railContentHeight, type RailScrollGeometry } from "@tentacle-tv/tv-core";

/**
 * La géométrie de la barre (« Mue TV », `.rail` et `.nv` de l'artefact) : UN
 * panneau haut comme l'écran, à 24 points des bords. En tête Rechercher, puis
 * la liste des pages ; ancré en bas, le bloc du PROFIL (les demandes en cours,
 * « Changer de profil », le compte).
 *
 * - Repliée : la colonne des icônes, sans panneau (`COLLAPSED_WIDTH`).
 *   Ouverte : la largeur de l'intitulé le plus long (mesurée,
 *   `navExpandedWidth`), bornée.
 * - Le bloc du profil n'est jamais caché ni poussé : c'est la liste qui
 *   s'arrête avant lui, et qui défile au-delà.
 *
 * Le moteur de focus calcule sa géométrie sur ces positions : rien ne bouge
 * sous lui quand la barre s'ouvre — seule la largeur des entrées change.
 * Exportée pour l'intégration : les ponts et les raccourcis du rail se posent
 * sur ces bords (`NavRailGeometry`, que la vue publie).
 */

const N = TV_STAGE.nav;
const SCREEN_HEIGHT = 1080;

/** Le panneau : son bord gauche, ses marges, ses angles. */
export const RAIL_LEFT = N.left;
export const PANEL_TOP = N.top;
export const MARGIN_BOTTOM = N.bottom;
export const PANEL_RADIUS = N.radius;
export const COLLAPSED_WIDTH = N.collapsedWidth;
/** La marge des entrées dans le panneau : sur les côtés, en haut et en bas. */
export const PAD_X = 24;
const PAD_Y = 20;

/** Une entrée : sa hauteur, sa largeur repliée, et le pas d'une entrée à la suivante. */
export const ITEM = N.itemHeight;
export const ITEM_WIDTH = COLLAPSED_WIDTH - PAD_X * 2;
export const ITEM_GAP = 4;
export const PITCH = ITEM + ITEM_GAP;
/** Le compte, en bas : plus haut, son portrait tient dedans. */
export const ACCOUNT_HEIGHT = 84;
export const PORTRAIT = 60;

/** Le pictogramme : centré dans la largeur repliée. */
export const ICON = N.icon;
export const ICON_PAD = (ITEM_WIDTH - ICON) / 2;
/** Le bord gauche d'un libellé dans son entrée, et la marge qui le suit. */
export const LABEL_LEFT = ICON_PAD + ICON + 22;
const LABEL_TAIL = 20;

/** Rechercher, puis la liste : une seule colonne régulière. */
export const SEARCH_TOP = PANEL_TOP + PAD_Y;
export const LIST_TOP = SEARCH_TOP + PITCH;
/** Entre la liste et le bloc du profil, au moins. */
const GROUP_GAP = 20;
/** La hauteur permise à l'élément posé au-dessus du profil. */
export const ACCESSORY_MAX = 240;

const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, value));

/** La liste, pour une hauteur visible : l'entrée focalisée reste à `comfort` des bords. */
export function listGeometry(viewport: number): RailScrollGeometry {
  // 180 : la marge que tvOS tient LUI-MÊME quand le focus natif fait défiler
  // la liste (mesurée au simulateur, au pavé, dans les deux sens) — les
  // défilements que la vue décide tombent là où tvOS les aurait posés.
  return { viewport, item: ITEM, pitch: PITCH, padTop: 0, padBottom: 0, comfort: 180 };
}

/**
 * L'intitulé « Bibliothèques » : l'index de l'entrée qu'il précède, ou -1. Il
 * ne paraît que si les bibliothèques se suivent en fin de liste — un ordre
 * choisi qui les mêle aux autres pages le ferait mentir. Il tient une CASE de
 * la liste, haute comme une entrée : le pas reste régulier, celui que le
 * défilement et les astuces comptent.
 */
export function captionIndex(keys: readonly string[]): number {
  const first = keys.findIndex((key) => libraryIdOf(key) !== null);
  if (first <= 0) return -1;
  return keys.slice(first).every((key) => libraryIdOf(key) !== null || key === RAIL_SHOW_ALL_KEY) ? first : -1;
}

/** La case d'une entrée, l'intitulé compté ; -1 reste -1. */
export const slotOf = (index: number, captionAt: number): number => (captionAt >= 0 && index >= captionAt ? index + 1 : index);
export const slotCount = (entries: number, captionAt: number): number => entries + (captionAt >= 0 ? 1 : 0);

/** Sur quelle hauteur une entrée s'estompe en approchant d'un bord qui cache la suite. */
export const FADE_DISTANCE = 104;

/** L'indicateur de position : une piste fine, à droite des entrées. */
export const INDICATOR = { width: 4, gap: 8, marginY: 10 } as const;

export interface NavLayoutInput {
  /** Les cases de la liste (`slotCount` ; Rechercher à part). */
  count: number;
  /** La hauteur de l'élément posé au-dessus du profil ; 0 sans lui. */
  accessoryHeight?: number;
  /** « Changer de profil » (Famille), une entrée juste au-dessus du profil. */
  switcher?: boolean;
}

export interface NavLayout {
  /** La hauteur visible de la liste ; son haut est `LIST_TOP`. */
  viewport: number;
  /** Le bas de la dernière entrée visible de la liste. */
  listBottom: number;
  /** Le bloc du profil, à l'écran : l'élément des demandes, « Changer de profil », le compte. */
  accessory: { top: number; height: number } | null;
  switcherTop: number | null;
  accountTop: number;
  /** Le haut du bloc du profil (son premier élément). */
  profileTop: number;
}

/**
 * Où va chaque chose, en points d'écran. Le bloc du profil d'abord, ancré en
 * bas ; puis la liste, qui prend la hauteur de ses entrées et défile dès
 * qu'elle rencontrerait le profil.
 */
export function navLayout({ count, accessoryHeight = 0, switcher = false }: NavLayoutInput): NavLayout {
  const height = clamp(accessoryHeight, 0, ACCESSORY_MAX);
  const accountTop = SCREEN_HEIGHT - MARGIN_BOTTOM - PAD_Y - ACCOUNT_HEIGHT;
  const switcherTop = switcher ? accountTop - PITCH : null;
  const above = switcherTop ?? accountTop;
  const accessory = height > 0 ? { top: above - ITEM_GAP - height, height } : null;
  const profileTop = accessory?.top ?? above;
  const wanted = railContentHeight(count, listGeometry(0));
  const viewport = Math.max(0, Math.min(wanted, profileTop - GROUP_GAP - LIST_TOP));
  return { viewport, listBottom: LIST_TOP + viewport, accessory, switcherTop, accountTop, profileTop };
}

/** Le centre vertical (écran) d'une case de la liste, liste en haut : ôter son défilement. */
export function listEntryCenter(slot: number): number {
  return LIST_TOP + slot * PITCH + ITEM / 2;
}

/** Le centre du compte, à l'écran (le bloc du bas ne défile pas). */
export function profileCenter(layout: NavLayout): number {
  return layout.accountTop + ACCOUNT_HEIGHT / 2;
}

/** Les largeurs naturelles des textes du rail, mesurées (points). */
export interface NavTextWidths {
  /** Le plus long libellé d'entrée, nom du compte compris. */
  label: number;
  /** La seconde ligne du profil. */
  caption: number;
}

/** Les bornes de la largeur ouverte. */
export const MIN_EXPANDED_WIDTH = N.minExpandedWidth;
export const MAX_EXPANDED_WIDTH = N.expandedWidth;

/**
 * La largeur du rail ouvert : celle de l'artefact, élargie à son intitulé le
 * plus long, bornée. Tant que rien n'est mesuré, la plus petite.
 */
export function navExpandedWidth(widths: NavTextWidths | null): number {
  if (!widths) return MIN_EXPANDED_WIDTH;
  const entry = PAD_X * 2 + LABEL_LEFT + Math.max(widths.label, widths.caption) + LABEL_TAIL;
  return clamp(Math.ceil(entry), MIN_EXPANDED_WIDTH, MAX_EXPANDED_WIDTH);
}

/** La largeur d'une entrée dans le rail ouvert, et celle de son libellé. */
export const expandedItemWidth = (expandedWidth: number): number => expandedWidth - PAD_X * 2;
export const labelWidthOf = (itemWidth: number): number => itemWidth - LABEL_LEFT - LABEL_TAIL;

/**
 * Ce que la vue publie à l'intégration (`onGeometry`) : où sont les blocs, et
 * la largeur du rail ouvert — les guides de focus se posent sur ces bords.
 */
export interface NavRailGeometry {
  left: number;
  collapsedWidth: number;
  expandedWidth: number;
  strip: { top: number; bottom: number };
  profile: { top: number; bottom: number };
}

export function railGeometryOf(layout: NavLayout, expandedWidth: number): NavRailGeometry {
  return {
    left: RAIL_LEFT,
    collapsedWidth: COLLAPSED_WIDTH,
    expandedWidth,
    strip: { top: SEARCH_TOP, bottom: layout.listBottom },
    profile: { top: layout.profileTop, bottom: layout.accountTop + ACCOUNT_HEIGHT },
  };
}

/** Deux géométries identiques : l'intégration ne se redessine pas pour rien. */
export function sameRailGeometry(a: NavRailGeometry | null, b: NavRailGeometry): boolean {
  return (
    !!a &&
    a.left === b.left &&
    a.collapsedWidth === b.collapsedWidth &&
    a.expandedWidth === b.expandedWidth &&
    a.strip.top === b.strip.top &&
    a.strip.bottom === b.strip.bottom &&
    a.profile.top === b.profile.top &&
    a.profile.bottom === b.profile.bottom
  );
}
