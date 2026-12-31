import { TV_STAGE } from "@tentacle-tv/theme";
import { revealOffset } from "@tentacle-tv/tv-core";
import type { FocusSectionReveal } from "../../focus/FocusSection";
import { GRID_GAP } from "./gridGeometry";

/**
 * Les cotes d'un MUR d'affiches (artefact « Mue TV », `.wallh` et `.wall`) : la
 * tête ne bouge jamais — les pastilles, ce que l'on vise, le spectre —, le mur
 * glisse dessous dans sa fenêtre. PUR.
 */
export const WALL = {
  left: TV_STAGE.contentLeft,
  right: TV_STAGE.safe.x,
  toolsTop: 60,
  tellTop: 163,
  spectrumTop: 402,
  /** Le haut de la fenêtre du mur : sans spectre, avec. */
  top: 410,
  topBelowSpectrum: 490,
  /** Ce que la fenêtre déborde des affiches, et son contenu en retrait : la place du cadre blanc. */
  bleed: 18,
  padTop: 16,
  padBottom: 40,
} as const;

/** La fenêtre du mur, en hauteur. */
export const wallViewport = (spectrum: boolean): number => 1080 - (spectrum ? WALL.topBelowSpectrum : WALL.top);

/** Le mur ne glisse que s'il le faut : l'affiche visée reste à 150 des bords de sa fenêtre (`data-sc="near"`). */
export const WALL_LINE_REVEAL: FocusSectionReveal = { mode: "nearest", margin: 150 };

/** Où le mur se pose quand le banc y fige le focus sur la ligne `line` : là où le focus l'aurait mené. */
export function frozenWallOffset({ line, lines, height, stride, rainbow }: { line: number; lines: number; height: number; stride: number; rainbow: boolean }): number {
  const content = WALL.padTop + lines * stride - GRID_GAP + WALL.padBottom;
  return revealOffset(WALL_LINE_REVEAL, { top: WALL.padTop + line * stride, height }, { viewport: wallViewport(rainbow), content, insetTop: 0, insetBottom: 0 }, 0);
}
