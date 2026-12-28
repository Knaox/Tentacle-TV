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

/** Au-delà, ce n'est plus un trait (34 sur iPhone, 24 sur Android) : ce sont les trois boutons du système, qui se touchent. */
const LINE_AT_MOST = 40;
export const overButtons = (safeBottom: number): boolean => safeBottom > LINE_AT_MOST;

/** Du bas de l'écran au bas de la barre : juste au-dessus de l'indicateur d'accueil, ou au-dessus des trois boutons entiers. */
export function barBottom(safeBottom: number): number {
  if (overButtons(safeBottom)) return safeBottom + 4;
  return safeBottom > 0 ? Math.max(safeBottom < 24 ? 14 : 18, safeBottom - 12) : 14;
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

/** Le doigt : jamais moins, même pour « Moi ». */
const MIN_TAB = 44;
/**
 * Entre un mot et le bord de son onglet : la bulle de l'onglet choisi ne touche ni son mot, ni celui d'à côté. Au large tant que
 * la barre le permet ; au plus petit corps, le strict nécessaire, avant de couper un mot.
 */
const WORD_ROOM = { least: 4, wide: 7 } as const;

/** Le corps des mots, en points. `base` : celui de la maquette, et celui auquel ils se mesurent. */
export const WORD = { min: 10, base: 11.5, max: 13.5, step: 0.25 } as const;
/** Un nom que l'app n'a pas choisi compte pour ça au plus quand on cherche le corps : seul, il ne rapetisse pas les autres. */
const BORROWED = 56;

export interface BarWord {
  /** Sa largeur naturelle au corps `WORD.base`. */
  width: number;
  /** L'app n'a pas choisi ce nom (une extension) : s'il faut couper, c'est lui. */
  borrowed?: boolean;
}

export interface BarFit {
  boxes: Box[];
  /** Le même corps pour tous. */
  size: number;
  /** La largeur donnée à chaque mot ; plus étroite que le mot, il se coupe d'un « … ». */
  words: number[];
}

/**
 * Les onglets dans la pilule : chacun à la largeur de son mot, le reste d'abord aux plus étroits (`levelled`). Trop serrés (petit écran, cinq
 * onglets, texte agrandi), tous les mots rapetissent ENSEMBLE, jusqu'à la taille des onglets d'Apple ; ensuite seulement un mot
 * se coupe. Aucun ne sort de son onglet : c'est de sa largeur que part celle de l'onglet, jamais l'inverse.
 */
export function fitTabs(words: readonly BarWord[], pillWidth: number, scale = 1): BarFit {
  const room = pillWidth - 2 * BAR.inset;
  const at = (size: number) => (size / WORD.base);
  // Cinq onglets sur 320 points : la cible se resserre elle aussi, plutôt que de sortir de la pilule.
  const least = Math.min(MIN_TAB, room / Math.max(1, words.length));
  const air = (size: number) => WORD_ROOM.least + (WORD_ROOM.wide - WORD_ROOM.least) * Math.min(1, (size - WORD.min) / (WORD.base - WORD.min));
  const need = (word: number, size: number) => Math.max(least, word + 2 * air(size));
  const sum = (list: readonly number[]) => list.reduce((a, b) => a + b, 0);
  const asked = ({ width, borrowed }: BarWord, size: number) => (borrowed ? Math.min(width, BORROWED) : width) * at(size);

  let size = Math.min(WORD.max, Math.max(WORD.base, WORD.base * scale));
  while (size > WORD.min && sum(words.map((word) => need(asked(word, size), size))) > room) size = Math.max(WORD.min, size - WORD.step);

  let shown = words.map((word) => asked(word, size));
  let spare = room - sum(shown.map((word) => need(word, size)));
  // Il reste de la place : elle va d'abord au nom qu'on avait borné.
  shown = shown.map((width, i) => {
    const wide = words[i].width * at(size);
    if (width >= wide || spare <= 0) return width;
    const more = Math.min(wide, width + spare);
    spare -= need(more, size) - need(width, size);
    return more;
  });
  if (spare < 0) shown = cut(shown, words, least, -spare);
  const widths = shown.map((word) => need(word, size));
  let x: number = BAR.inset;
  const boxes = levelled(widths, Math.max(0, room - sum(widths))).map((w) => {
    const box = { x, y: BAR.inset, w, h: BAR.height - 2 * BAR.inset };
    x += box.w;
    return box;
  });
  return { boxes, size, words: shown };
}

/**
 * La place qui reste va aux onglets les plus étroits, jusqu'à ce qu'ils se valent : à parts égales, « Moi » gardait une bulle deux fois
 * plus étroite que « Bibliothèque », et son visage paraissait écrasé entre les autres.
 */
function levelled(widths: readonly number[], spare: number): number[] {
  const out = [...widths];
  for (let left = spare; left > 0.01;) {
    const low = Math.min(...out);
    const lowest = out.flatMap((w, i) => (w - low < 0.01 ? [i] : []));
    const above = Math.min(...out.filter((w) => w - low >= 0.01));
    const step = Math.min(left / lowest.length, above - low);
    for (const i of lowest) out[i] += step;
    left -= step * lowest.length;
  }
  return out;
}

/** Le mot le plus long rend sa place, point par point ; un nom d'extension avant les nôtres, tant qu'il en reste de quoi le lire. */
function cut(shown: readonly number[], words: readonly BarWord[], least: number, over: number): number[] {
  const out = [...shown];
  const floor = least - 2 * WORD_ROOM.least;
  for (let left = over; left > 0;) {
    const widest = (of: (i: number) => boolean) => out.reduce((best, w, i) => (of(i) && w > (out[best] ?? floor) ? i : best), -1);
    const borrowed = widest((i) => !!words[i].borrowed);
    const at = borrowed >= 0 ? borrowed : widest(() => true);
    if (at < 0) break;
    const less = Math.min(1, left, out[at] - floor);
    out[at] -= less;
    left -= less;
  }
  return out;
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

// --- La barre qu'on glisse (`bar/useBarSlide`) : lue sur le fil d'interface.

/** Le milieu d'un onglet. */
export function middleOf(tabs: readonly Box[], index: number): number {
  "worklet";
  const box = tabs[index];
  return box ? box.x + box.w / 2 : 0;
}

/** L'onglet sous le doigt ; au-delà des bouts, le premier ou le dernier. */
export function tabUnder(x: number, tabs: readonly Box[]): number {
  "worklet";
  for (let i = 0; i < tabs.length; i += 1) if (x < tabs[i].x + tabs[i].w) return i;
  return tabs.length - 1;
}

/** La largeur de la bulle : celle de l'onglet dont elle est au milieu, et entre deux, entre les deux. */
export function widthAt(x: number, tabs: readonly Box[]): number {
  "worklet";
  for (let i = 1; i < tabs.length; i += 1) {
    const to = middleOf(tabs, i);
    if (x > to) continue;
    const from = middleOf(tabs, i - 1);
    const part = Math.max(0, (x - from) / (to - from));
    return tabs[i - 1].w + (tabs[i].w - tabs[i - 1].w) * part;
  }
  return tabs[tabs.length - 1]?.w ?? 0;
}
