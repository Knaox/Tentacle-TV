/**
 * LES BANDES de « Qui regarde ? » : tous les profils bord à bord — empilés sur un téléphone, côte à côte sur une tablette.
 * Et le chemin d'un portrait, de sa bande à l'écran entier : une transformation, jamais une mise en page par image.
 * Module PUR : testé sous vitest.
 */
export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Bands {
  /** Des colonnes (tablette), ou des bandes empilées (téléphone). */
  across: boolean;
  boxes: Box[];
  /** Toute la longueur ; plus grande que l'écran, elle défile. */
  length: number;
}

/** Sous cette taille un visage ne se reconnaît plus : la rangée défile. */
const MIN_BAND = 116;
const MIN_COLUMN = 168;
/** Ce qu'un nom et sa précision prennent au bas d'une bande : sous l'heure du téléphone, la première leur garde cette place. */
const LABEL = 96;
/** Quand la liste défile, ce qu'on voit de la bande coupée par le pied : assez pour savoir qu'il y en a d'autres. */
const PEEK = 0.42;

/** `top` : ce que la barre d'état couvre. Trop basse pour elle et son nom, la première bande grandit ; les autres se partagent le reste. */
export function bandsOf(count: number, screen: { width: number; height: number }, pad: boolean, top = 0): Bands {
  const room = pad ? screen.width : screen.height;
  const each = Math.max(room / Math.max(1, count), pad ? MIN_COLUMN : MIN_BAND);
  if (pad) return { across: true, boxes: Array.from({ length: count }, (_, i) => ({ x: i * each, y: 0, width: each, height: screen.height })), length: each * count };
  const first = Math.max(each, top + LABEL);
  const share = (room - first) / Math.max(1, count - 1);
  // Trop de profils : on n'en montre qu'un compte et un bout du suivant. Tombée juste, la dernière bande cachait qu'il en restait.
  const rest = first === each && each > MIN_BAND ? each : share >= MIN_BAND ? share : (room - first) / (Math.max(1, Math.floor((room - first) / MIN_BAND - PEEK)) + PEEK);
  const boxes = Array.from({ length: count }, (_, i) => ({ x: 0, y: i === 0 ? 0 : first + (i - 1) * rest, width: screen.width, height: i === 0 ? first : rest }));
  return { across: false, boxes, length: first + rest * (count - 1) };
}

/** La hauteur du pied, sans le bord bas : « Gérer les profils » et la case, l'un sur l'autre au téléphone, côte à côte sur tablette. */
export function whoFootHeight({ asks, manages, pad }: { asks: boolean; manages: boolean; pad: boolean }): number {
  if (!asks && !manages) return 0;
  if (pad) return 72;
  return asks && manages ? 102 : 62;
}

/** Où regarder dans un portrait, en parts : le visage reste dans le cadre (`object-position` de la maquette). */
export const FOCUS = { band: { x: 0.5, y: 0.32 }, column: { x: 0.5, y: 0.5 } } as const;

/** Où tombe une image CARRÉE posée en « cover » dans une boîte. */
export function coverOf(box: Box, focus: { x: number; y: number }): { x: number; y: number; side: number } {
  const side = Math.max(box.width, box.height);
  return { x: box.x - (side - box.width) * focus.x, y: box.y - (side - box.height) * focus.y, side };
}

/** Ce qui ramène un portrait plein écran exactement sur sa bande : le départ de son ouverture. */
export function shrinkTo(box: Box, screen: { width: number; height: number }, focus: { x: number; y: number }): { scale: number; x: number; y: number } {
  const from = coverOf(box, focus);
  const to = coverOf({ x: 0, y: 0, ...screen }, focus);
  const scale = from.side / to.side;
  const middle = { x: screen.width / 2, y: screen.height / 2 };
  return { scale, x: from.x - (middle.x + scale * (to.x - middle.x)), y: from.y - (middle.y + scale * (to.y - middle.y)) };
}
