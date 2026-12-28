/** Où se pose une feuille, et d'où elle vient. Pur : `css/base.css` et `css/pad.css` de la maquette. */
import type { SheetPlacement } from "./sheetStore";

export type SheetShape = "bottom" | "card" | "side";

export interface SheetRoom {
  width: number;
  height: number;
  safeTop: number;
  safeBottom: number;
  /** Ce que l'encoche prend à droite, et seulement si elle y est (`useCutoutRight`). */
  safeRight: number;
  /** Ce que le clavier couvre. */
  keyboard: number;
}

export interface SheetFrame {
  shape: SheetShape;
  left?: number;
  right?: number;
  top?: number;
  bottom?: number;
  width?: number;
  maxHeight: number;
  radius: number;
}

/** La marge d'un contenu de feuille, à droite comme à gauche. */
export const SHEET_GUTTER = 20;
/** L'écart d'une feuille au bord de l'écran, au bord droit. */
const SIDE_GAP = 10;

export function sheetFrame(placement: SheetPlacement, pad: boolean, room: SheetRoom): SheetFrame {
  if (placement === "side" && (pad || room.width > room.height)) {
    // L'îlot est à droite : elle se pose à côté de lui, jamais dessous. Il y perçait ses puces et ses résumés.
    const right = Math.max(SIDE_GAP, room.safeRight);
    // Sous la barre d'état d'une tablette : l'heure et la batterie ne se posent pas sur son titre.
    const top = SIDE_GAP + room.safeTop;
    return {
      shape: "side", right, top, bottom: SIDE_GAP, width: pad ? 400 : 350, maxHeight: room.height - top - SIDE_GAP, radius: 28,
    };
  }
  if (pad) {
    const width = Math.min(500, room.width - 80);
    const free = room.height - room.keyboard;
    return { shape: "card", left: (room.width - width) / 2, width, maxHeight: Math.min(free * 0.78, free - room.safeTop - 24), radius: 30 };
  }
  const free = room.height - room.keyboard - room.safeTop;
  return { shape: "bottom", left: 8, right: 8, bottom: 8 + room.keyboard, maxHeight: Math.min(room.height * 0.86, free - 16), radius: 32 };
}

export type CutoutSide = "left" | "right" | "unknown";

/** La marge de droite, sans celle qu'iOS rend par symétrie quand l'îlot est à gauche. Sens inconnu : on s'en écarte. */
export function cutoutRight(safe: { left: number; right: number }, side: CutoutSide): number {
  return side === "left" && safe.left === safe.right ? 0 : safe.right;
}

/** La distance qu'elle parcourt pour sortir entièrement de l'écran. */
export function sheetTravel(frame: SheetFrame, size: number, room: SheetRoom): number {
  if (frame.shape === "side") return (frame.width ?? 0) + (frame.right ?? 0) + 30;
  if (frame.shape === "card") return room.height / 2 + size / 2 + 20;
  return size + (frame.bottom ?? 0) + 20;
}

/** Lâchée : elle se ferme si l'élan l'emmène au-delà des quatre dixièmes de sa course. */
export function sheetCloses(at: number, velocity: number, travel: number): boolean {
  "worklet";
  return at + velocity * 0.16 > travel * 0.42;
}
