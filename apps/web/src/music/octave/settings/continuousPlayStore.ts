/**
 * Octave (web) — « Lecture continue » (M-17), un réglage de l'APPAREIL allumé par défaut (règle et clé partagées :
 * `@tentacle-tv/shared/octave` › `playModes.ts`). Le lecteur le suit (`OctavePlayerProvider`), les Réglages
 * d'Octave l'écrivent.
 */

import { useSyncExternalStore } from "react";
import { OCTAVE_CONTINUOUS_KEY, octaveContinuousOn } from "@tentacle-tv/shared/octave";

const listeners = new Set<() => void>();

export function isContinuousPlayOn(): boolean {
  try {
    return octaveContinuousOn(localStorage.getItem(OCTAVE_CONTINUOUS_KEY));
  } catch {
    return true;
  }
}

export function setContinuousPlay(on: boolean): void {
  try {
    if (on) localStorage.removeItem(OCTAVE_CONTINUOUS_KEY);
    else localStorage.setItem(OCTAVE_CONTINUOUS_KEY, "0");
  } catch {
    /* stockage refusé : le réglage ne survivra pas à la fermeture */
  }
  for (const listener of [...listeners]) listener();
}

export function subscribeContinuousPlay(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useContinuousPlay(): boolean {
  return useSyncExternalStore(subscribeContinuousPlay, isContinuousPlayOn, () => true);
}
