import { describe, expect, it } from "vitest";
import { NEUTRAL_ENERGY } from "@tentacle-tv/shared/octave";
import { WAVE_START, stepWave, waveNewTrack } from "./waveDrive";

/** Rejoue une suite de niveaux mesurés tous les 100 ms. */
function play(levels: readonly (number | null)[], from = WAVE_START) {
  return levels.reduce((state, level) => stepWave(state, level, 100), from);
}

describe("la vague suit le niveau réel du son", () => {
  it("sans mesure, rien ne bouge (aucune énergie inventée)", () => {
    expect(play([null, null, null])).toEqual(WAVE_START);
    expect(WAVE_START.energy.energy).toBeCloseTo(NEUTRAL_ENERGY, 5);
  });

  it("un coup au-dessus du niveau du moment fait une impulsion, qui retombe vite", () => {
    const steady = play(Array(30).fill(-20));
    expect(steady.punch).toBeLessThan(0.05);
    const hit = stepWave(steady, -12, 100);
    expect(hit.punch).toBeGreaterThan(0.7);
    const after = play(Array(6).fill(-20), hit);
    expect(after.punch).toBeLessThan(0.2);
  });

  it("une montée d'intensité fait monter l'énergie, un passage doux la fait redescendre", () => {
    const quiet = play(Array(50).fill(-30));
    const loud = play(Array(10).fill(-14), quiet);
    expect(loud.energy.energy).toBeGreaterThan(quiet.energy.energy + 0.2);
  });

  it("un silence ne fait pas d'impulsion", () => {
    const steady = play(Array(10).fill(-20));
    expect(stepWave(steady, -120, 100).punch).toBeLessThanOrEqual(steady.punch);
  });

  it("un nouveau titre repart sur sa propre moyenne, sans retombée au raccord", () => {
    const state = play(Array(20).fill(-15));
    const next = waveNewTrack(state);
    expect(next.energy.meanDb).toBeNull();
    expect(next.energy.energy).toBe(state.energy.energy);
  });
});
