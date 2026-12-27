/**
 * Octave (mobile) — ce que le SON fait à la vague de « À l'écoute », pur (`waveDrive.test.ts`). Son niveau réel (dBFS, dix
 * mesures par seconde) donne :
 * - l'ÉNERGIE, la règle de la houle du bureau (`stepEnergy`, partagée) : normalisée sur le titre en cours, attaque ~0,2 s,
 *   relâchement ~1 s — la hauteur de fond ;
 * - l'IMPULSION : ce qui dépasse le niveau du moment (une grosse caisse, une attaque) — montée en ~60 ms, retombée en
 *   ~280 ms.
 * Sans mesure (pause, pas de module), rien n'est inventé.
 */

import { ENERGY_START, newTrack, stepEnergy, type EnergyState } from "@tentacle-tv/shared/octave";

export interface WaveState {
  energy: EnergyState;
  /** 0..1 : la crête du moment. */
  punch: number;
  /** Le niveau « de fond » rapide (dBFS) auquel l'impulsion se compare, `null` avant la première mesure. */
  fastDb: number | null;
}

export const WAVE_START: WaveState = { energy: ENERGY_START, punch: 0, fastDb: null };

export const WAVE_TUNING = {
  /** La moyenne rapide qui sert de référence à l'impulsion. */
  fastMs: 450,
  /** Un dépassement de tant de dB fait une impulsion pleine. */
  punchFullDb: 6,
  punchRiseMs: 60,
  punchFallMs: 280,
  /** Sous ce niveau : un silence (pas d'impulsion). */
  floorDb: -50,
} as const;

const clamp01 = (n: number): number => (n < 0 ? 0 : n > 1 ? 1 : n);
const follow = (dtMs: number, tauMs: number): number => 1 - Math.exp(-dtMs / tauMs);

export function waveNewTrack(state: WaveState): WaveState {
  return { energy: newTrack(state.energy), punch: state.punch, fastDb: null };
}

/** Une mesure de plus (`null` : pas de mesure, l'état ne bouge pas). */
export function stepWave(state: WaveState, levelDb: number | null, dtMs: number): WaveState {
  if (levelDb === null || !Number.isFinite(levelDb)) return state;
  const t = WAVE_TUNING;
  const dt = dtMs <= 0 ? 0 : dtMs > 2_000 ? 2_000 : dtMs;
  const energy = stepEnergy(state.energy, levelDb, dt);
  const audible = levelDb >= t.floorDb;
  const fastDb = !audible ? state.fastDb : state.fastDb === null ? levelDb : state.fastDb + (levelDb - state.fastDb) * follow(dt, t.fastMs);
  const target = audible && state.fastDb !== null ? clamp01((levelDb - state.fastDb) / t.punchFullDb) : 0;
  const tau = target > state.punch ? t.punchRiseMs : t.punchFallMs;
  return { energy, punch: state.punch + (target - state.punch) * follow(dt, tau), fastDb };
}
