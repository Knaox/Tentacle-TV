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

export function bandsOf(count: number, screen: { width: number; height: number }, pad: boolean): Bands {
  const room = pad ? screen.width : screen.height;
  const each = Math.max(room / Math.max(1, count), pad ? MIN_COLUMN : MIN_BAND);
  const boxes = Array.from({ length: count }, (_, i) => (pad
    ? { x: i * each, y: 0, width: each, height: screen.height }
    : { x: 0, y: i * each, width: screen.width, height: each }));
  return { across: pad, boxes, length: each * count };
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
