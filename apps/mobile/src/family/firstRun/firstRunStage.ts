/**
 * Où en est le premier lancement. Ses étapes sont dites par le moteur, qui n'en rend aucune hors ligne ; mais le serveur
 * peut se couper après sa réponse : la page n'aurait plus rien à lire, et couvrirait l'accueil hors ligne pour le dire.
 * Elle attend alors, ouverte ou non, sans rien marquer. Module PUR : testé sous vitest.
 */
import type { FirstRunStep } from "@tentacle-tv/core/generated/FirstRunStep";

export interface FirstRunStage {
  /** L'étape à l'écran. */
  step: FirstRunStep | null;
  /** Il y a de quoi montrer : on guette son tour. */
  waiting: boolean;
}

const NOTHING: FirstRunStage = { step: null, waiting: false };

/** `at` : l'étape où l'on en est ; -1 : pas encore ouvert. */
export function firstRunStage(due: readonly FirstRunStep[] | null, at: number, online: boolean): FirstRunStage {
  if (!online || due === null) return NOTHING;
  return { step: due[at] ?? null, waiting: at < 0 && due.length > 0 };
}
