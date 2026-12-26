/**
 * Un mouvement demandé pour le seul changement d'écran qui suit : changer d'onglet depuis une fiche fond
 * la fiche au lieu de la replier dans une carte d'un onglet qu'on ne regarde plus.
 */
import type { MotionMode } from "./zoomGeometry";

let asked: { how: MotionMode; at: number } | null = null;

export function setNextHow(how: MotionMode): void {
  asked = { how, at: Date.now() };
}

export function takeNextHow(): MotionMode | null {
  const next = asked && Date.now() - asked.at < 400 ? asked.how : null;
  asked = null;
  return next;
}
