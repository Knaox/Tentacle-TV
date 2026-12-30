import type { Direction } from "../input/keys";
import { RATING_ENTRY, RATING_SCORES } from "./sheetKeys";

/**
 * L'ÉCHELLE HORIZONTALE de la note, dans le volet d'une carte : ce qu'elle
 * vise et ce qu'elle montre, selon le focus de ses crans (artefact « Mue TV »,
 * `panneau`).
 *
 * - La VISÉE suit le focus : le cran focalisé ; au flou, elle ne tombe que si
 *   c'était elle (le focus passé au voisin l'a déjà remplacée).
 * - Le CENTRE est la visée, sinon la note posée, sinon 5 ; « Retirer la
 *   note » vient après le 10 : la règle glisse pour poser ce cran au milieu.
 * - La grande valeur et les étoiles disent TOUJOURS le cran du centre : ce
 *   qu'on lit et ce que montre l'échelle ne se contredisent jamais. Au
 *   retrait, « … » et cinq étoiles éteintes.
 * - Le RETRAIT est toujours là, note posée ou non.
 * - GAUCHE / DROITE passent au cran voisin (sur tvOS, par la géométrie seule :
 *   chaque cran touche ses voisins) ; DROITE bute sur le retrait, GAUCHE sur 1.
 */

/** Ce que vise le focus de l'échelle : un cran, ou le retrait. */
export type RulerAim = number | "remove";

/** L'index du retrait : après le dernier cran. */
export const RULER_REMOVE_INDEX = RATING_SCORES.length;

/** Le focus arrive sur un cran (`focused`) ou le quitte : la visée qui en résulte. */
export function rulerAimAfter(now: RulerAim | null, next: RulerAim, focused: boolean): RulerAim | null {
  if (focused) return next;
  return now === next ? null : now;
}

/** L'index du cran posé au centre de la fenêtre. */
export function rulerCenterIndex(aim: RulerAim | null, current: number | null): number {
  if (aim === "remove") return RULER_REMOVE_INDEX;
  return (typeof aim === "number" ? aim : current ?? RATING_ENTRY) - 1;
}

/** Ce que le volet dit de la note. */
export interface RulerReading {
  /** La note écrite en grand et en étoiles, sur 10 ; `null` : « … », cinq étoiles éteintes. */
  score: number | null;
  /** Ce qui la nomme : « Votre note », « Votre note, enregistrée » (le cran montré est celui qui est
   *  posé), « Pas encore noté » (le retrait visé, plus rien à retirer). */
  label: "yours" | "saved" | "unrated";
}

export function rulerReading(aim: RulerAim | null, current: number | null, pending: boolean): RulerReading {
  if (pending) return { score: null, label: "yours" };
  if (aim === "remove") return { score: null, label: current === null ? "unrated" : "yours" };
  const score = aim ?? current ?? RATING_ENTRY;
  return { score, label: score === current ? "saved" : "yours" };
}

/** Une étoile vaut deux points : pleine, à demi, ou éteinte (`star` : 1 à 5). */
export function rulerStar(score: number | null, star: number): "full" | "half" | "empty" {
  const points = (score ?? 0) - (star - 1) * 2;
  if (points >= 2) return "full";
  return points === 1 ? "half" : "empty";
}

/** GAUCHE / DROITE depuis un cran : le cran atteint (le même à une butée). */
export function rulerStep(aim: RulerAim, direction: Direction): RulerAim {
  const last = RATING_SCORES[RATING_SCORES.length - 1];
  if (direction === "droite") return aim === "remove" || aim >= last ? "remove" : aim + 1;
  if (direction === "gauche") {
    if (aim === "remove") return last;
    return aim > RATING_SCORES[0] ? aim - 1 : aim;
  }
  return aim;
}
