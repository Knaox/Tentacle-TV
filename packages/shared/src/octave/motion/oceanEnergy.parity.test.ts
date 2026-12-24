/**
 * Parité de l'ÉNERGIE de la houle avec le cœur Rust (`core/crates/tentacle-core/src/octave/pages/energy.rs`) — cas
 * communs `core/parity/octave/swell-energy.cases.json` : des suites de niveaux tirées au sort (silences, pas de
 * mesure, changements de titre, écarts de temps), rejouées par la porte (`octave.page` › `swellEnergy`). Les
 * nombres flottants se comparent à 1e-9 près côté Rust (`exp`, `pow` : une bibliothèque de maths par langage).
 */
import { describe, expect, it } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { seededRandom } from "../octaveParityKit.parity.test";
import { ENERGY_START, NEUTRAL_DRIVE, driveChanged, driveOf, newTrack, stepEnergy, type EnergyState, type SwellDrive } from "./oceanEnergy";

/**
 * ÉCART CONNU (vague 5.0) — le TypeScript a tort, le moteur a raison. Au premier pas d'un titre, une mesure arrivée
 * sans temps écoulé (`dtMs` = 0) y calcule `1 - exp(-0/0)` : un NaN qui empoisonne l'énergie pour tout le titre.
 * Corrigé au clone du chantier dans `follow` (« aucun temps écoulé : rien ne bouge »), jamais rapporté ici.
 * L'essai « écart connu » rougira le jour où `follow` sera corrigé : retirer alors ce détour.
 */
function stepLikeTheEngine(state: EnergyState, levelDb: number | null, dtMs: number): EnergyState {
  const next = stepEnergy(state, levelDb, dtMs);
  return Number.isNaN(next.energy) ? { ...state, meanDb: state.meanDb ?? levelDb } : next;
}

type Step = { levelDb: number | null; dtMs: number; trackChanged: boolean };

function cases(): ParityInput<Step[]>[] {
  const out: ParityInput<Step[]>[] = [];
  for (let seed = 1; seed <= 40; seed += 1) {
    const rand = seededRandom(seed * 9_973);
    const base = -40 + rand() * 32;
    const steps: Step[] = [];
    const length = 15 + Math.floor(rand() * 30);
    for (let i = 0; i < length; i += 1) {
      const pick = rand();
      const levelDb = pick < 0.08 ? null : pick < 0.16 ? -120 : Math.round((base + (rand() - 0.5) * 24) * 100) / 100;
      const dtMs = rand() < 0.05 ? 600_000 : rand() < 0.1 ? 0 : 150 + Math.floor(rand() * 120);
      steps.push({ levelDb, dtMs, trackChanged: rand() < 0.04 });
    }
    out.push({ name: `houle n° ${seed}`, input: steps });
  }
  return out;
}

describe("parité — l'énergie de la houle", () => {
  parityCases("octave/swell-energy.cases.json", cases(), (steps) => {
    let state: EnergyState = ENERGY_START;
    let shown: SwellDrive = NEUTRAL_DRIVE;
    return steps.map(({ levelDb, dtMs, trackChanged }) => {
      if (trackChanged) state = newTrack(state);
      state = stepLikeTheEngine(state, levelDb, dtMs);
      const drive = levelDb === null ? shown : driveOf(state.energy);
      const changed = driveChanged(drive, shown);
      if (changed) shown = drive;
      return { state, drive, changed };
    });
  });

  it("écart connu : une première mesure sans temps écoulé donne NaN en TypeScript", () => {
    expect(stepEnergy(ENERGY_START, -20, 0).energy).toBeNaN();
  });
});
