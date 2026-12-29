/**
 * Octave (mobile) — ce qu'Octave RETIENT de Tentacle : en mode Octave, et au lancement en Octave jusqu'à la première sortie, les
 * recouvrements de démarrage de Tentacle (règle : `tentacleOverlays.ts`).
 */

import { useSyncExternalStore } from "react";
import { isOctaveMode, subscribeOctaveMode } from "../mode/octaveModeStore";
import { octaveLaunch } from "./octaveLaunch";
import { tentacleHeldNow } from "./tentacleOverlays";

let released = false;
subscribeOctaveMode(() => {
  if (!isOctaveMode()) released = true;
});

/** Tentacle est-il retenu (mode Octave, ou lancement en Octave jamais quitté) ? */
export function isTentacleHeld(): boolean {
  return tentacleHeldNow({ octaveMode: isOctaveMode(), launchedInOctave: octaveLaunch().inOctave, released });
}

/** Suit le mode Octave (entrée, sortie) : `isTentacleHeld` en dépend. */
export function useTentacleHeld(): boolean {
  return useSyncExternalStore(subscribeOctaveMode, isTentacleHeld, isTentacleHeld);
}
