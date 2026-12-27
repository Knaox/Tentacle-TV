/**
 * QUITTER UNE PAGE L'ARRÊTE OÙ ON L'A LAISSÉE. Le doigt qui ouvre un film repart parfois aussitôt : tant que l'écran neuf
 * n'est pas posé, ce geste fait défiler la page d'avant, et son élan continue dessous. On revenait sur un accueil parti
 * tout seul une page plus bas.
 */
export interface Drag {
  /** Où était la page quand le doigt s'est posé, et quand (ms). */
  from: number;
  at: number;
  /** Le doigt y est encore. */
  down: boolean;
}

export const NO_DRAG: Drag = { from: 0, at: -Infinity, down: false };

/** Un geste né si peu avant le départ vient après l'appui qui a ouvert l'autre page : on ne l'a pas voulu ici. */
const STRAY_MS = 700;
/** Sans un mouvement depuis ce temps, la page est posée. */
const STILL_MS = 80;

/** Où la page doit rester, si elle bouge encore au moment où on la quitte. `null` : elle est posée, il n'y a rien à faire. */
export function placeOnLeave(now: number, y: number, movedAt: number, drag: Drag): number | null {
  "worklet";
  if (!drag.down && now - movedAt > STILL_MS) return null;
  return Math.max(0, now - drag.at <= STRAY_MS ? drag.from : y);
}
