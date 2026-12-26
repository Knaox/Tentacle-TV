/**
 * Octave (mobile) — « Transition douce » : le réglage est au moteur, qui l'écrit et l'applique (`../player/musicSettings.ts`).
 * La page « Réglages d'Octave » le lit et l'écrit par ces noms.
 */

export { CROSSFADE_DEFAULT_MS, CROSSFADE_MAX_S, CROSSFADE_MIN_S } from "@tentacle-tv/shared/octave";
export { setCrossfadeMs, useCrossfadeMs } from "../player/musicSettings";
