/**
 * La barre du bas, en rectangles : où va chaque pièce selon l'état. Fonctions pures, d'après
 * `css/phone.css` de la maquette. La barre change d'état d'un coup (un rendu) ; Reanimated porte chaque
 * pièce de son rectangle au suivant, sans mise en page par image.
 */

/** `full` : tous les onglets. `folded` : repliée en descendant. `search` : la loupe est devenue un champ. */
export type BarState = "full" | "folded" | "search";

export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

export const BAR = {
  height: 62,
  /** Marge de chaque côté de l'écran. */
  side: 14,
  /** Entre la pilule des onglets et la loupe : 72 de pas, 62 de verre. */
  gap: 10,
  inset: 4,
  miniHeight: 58,
  miniRise: 70,
  /** Ce qu'une page laisse sous son dernier contenu, au-dessus de la barre. */
  breath: 46,
} as const;

/** Du bas de l'écran au bas de la barre : juste au-dessus de l'indicateur d'accueil. */
export function barBottom(safeBottom: number): number {
  return safeBottom > 0 ? Math.max(14, safeBottom - 12) : 14;
}

export function pillBox(state: BarState, width: number): Box {
  return { x: 0, y: 0, w: state === "full" ? width - BAR.height - BAR.gap : BAR.height, h: BAR.height };
}

export function searchBox(state: BarState, width: number): Box {
  const w = state === "search" ? width - BAR.height - BAR.gap : BAR.height;
  return { x: width - w, y: 0, w, h: BAR.height };
}

/** Le mini-lecteur : au-dessus de la barre ; repliée, il se glisse entre l'onglet et la loupe. */
export function miniBox(state: BarState, width: number): Box {
  if (state === "folded") {
    const x = BAR.height + 8;
    return { x, y: 0, w: width - 2 * x, h: BAR.height };
  }
  return { x: 0, y: -(BAR.miniRise - (BAR.height - BAR.miniHeight)), w: width, h: BAR.miniHeight };
}

const MIN_TAB = 46;
const TAB_PADDING = 6;

/**
 * Les onglets dans la pilule : chacun à la largeur de son mot, le reste partagé à parts égales. Trop
 * serrés (petit écran, mots longs), ils se resserrent ensemble, jamais sous la cible du doigt.
 */
export function tabBoxes(labels: readonly number[], pillWidth: number): Box[] {
  const room = pillWidth - 2 * BAR.inset;
  const wanted = labels.map((w) => Math.max(MIN_TAB, w + TAB_PADDING));
  const total = wanted.reduce((a, b) => a + b, 0);
  const widths = total <= room ? wanted.map((w) => w + (room - total) / labels.length) : shrink(wanted, room);
  let x = BAR.inset;
  return widths.map((w) => {
    const box = { x, y: BAR.inset, w, h: BAR.height - 2 * BAR.inset };
    x += w;
    return box;
  });
}

function shrink(wanted: number[], room: number): number[] {
  const over = wanted.reduce((sum, w) => sum + (w - MIN_TAB), 0);
  const spare = room - MIN_TAB * wanted.length;
  if (over <= 0 || spare <= 0) return wanted.map(() => room / wanted.length);
  return wanted.map((w) => MIN_TAB + ((w - MIN_TAB) / over) * spare);
}

/** Repliée, l'onglet actif reste seul, au centre de son rond. */
export function foldedTabBox(): Box {
  const size = BAR.height - 2 * BAR.inset;
  return { x: BAR.inset, y: BAR.inset, w: size, h: size };
}

/** Ce que la barre prend au bas de l'écran, mini-lecteur compris (sans la respiration). */
export function barFootprint(safeBottom: number, mini: boolean): number {
  return barBottom(safeBottom) + BAR.height + (mini ? BAR.miniRise : 0);
}

/** Ce qui sépare le mini-lecteur de la barre. */
const CLEAR = -(miniBox("full", 0).y + BAR.miniHeight);

/**
 * La barre revient d'en bas (une page sans barre se referme) : à plus que ça de sa place, le mini-lecteur traverse celle des
 * onglets. Un doigt qui visait un onglet rouvrait « À l'écoute », comme si la page congédiée remontait.
 */
export function isPassing(offset: number): boolean {
  "worklet";
  return offset > CLEAR;
}

const holds = ({ x, y, w, h }: Box, px: number, py: number) => px >= x && px < x + w && py >= y && py < y + h;

/** Ce qui SERA sous le doigt une fois la barre revenue : le rang d'un onglet, la loupe, ou rien. */
export function restingAt(px: number, py: number, state: BarState, width: number, tabs: readonly Box[], lit: number): number | "search" | null {
  if (state !== "search" && holds(searchBox(state, width), px, py)) return "search";
  if (!holds(pillBox(state, width), px, py)) return null;
  if (state !== "full") return lit;
  const at = tabs.findIndex((box) => px < box.x + box.w);
  return at < 0 ? tabs.length - 1 : at;
}
