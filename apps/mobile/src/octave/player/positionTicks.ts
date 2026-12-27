/**
 * Octave (mobile) — la position vue par ce qui la DESSINE, pur : un entier qui ne change que si l'image change. Le son dit sa
 * position quatre fois par seconde ; le filet du mini-lecteur n'avance que d'un point à la fois. Redessiner entre deux,
 * c'est un rendu pour rien (batterie).
 */

import type { MusicPosition } from "./music";

/** La fraction jouée (0 → 1), `0` sans durée connue. */
export function playedFraction(positionMs: number, durationMs: number | null): number {
  if (durationMs === null || durationMs <= 0) return 0;
  return Math.min(1, Math.max(0, positionMs / durationMs));
}

/** Les points remplis d'une ligne de `width` points : un entier, la ligne avance d'un point à la fois. */
export function filledPoints(position: Pick<MusicPosition, "positionMs" | "durationMs">, width: number): number {
  if (width <= 0) return 0;
  return Math.round(playedFraction(position.positionMs, position.durationMs) * width);
}
