/**
 * Parité de la cause d'un passage hors ligne avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/connectivity/reducer.rs`) :
 * la suite des mesures, la cause retenue, ce qui vaut instantané à reconstruire.
 */
import { describe } from "vitest";
import type { HysteresisConfig } from "./connectivityMachine";
import { applyProbe, initialConnectivityCore, isDeviceSideReason, type OfflineReason, type ProbeMeasure } from "./connectivityReducer";

import { parityCases } from "@tentacle-tv/core/parity";

interface Step {
  measure: ProbeMeasure;
  now: number;
  /** null : l'argument n'est pas donné (lien présent). */
  linkDown: boolean | null;
}

const CONFIGS: HysteresisConfig[] = [{ flipThreshold: 2, dwellMs: 10_000 }, { flipThreshold: 1, dwellMs: 0 }, { flipThreshold: 3, dwellMs: 2_500 }];
const REASONS: OfflineReason[] = ["backend", "jellyfin", "network", "timeout", null];
const LATENCIES: Array<number | null> = [null, 40, 1_199, 1_200, 1_200.5, 3_000, 0, -5];

const INPUTS: Array<{ name: string; input: { cfg: HysteresisConfig; steps: Step[] } }> = [];
for (let scenario = 0; scenario < 60; scenario += 1) {
  const steps: Step[] = [];
  let now = 1_000 + scenario;
  for (let step = 0; step < 7; step += 1) {
    const turn = scenario * 5 + step * (1 + (scenario % 6));
    now += [500, 2_000, 6_000, 12_000][turn % 4]!;
    const ok = (turn >> (scenario % 2)) % 3 !== 0;
    steps.push({
      measure: { ok, reason: ok && turn % 7 !== 0 ? null : REASONS[turn % REASONS.length]!, latencyMs: LATENCIES[(turn + scenario) % LATENCIES.length]! },
      now,
      linkDown: [null, false, true, false][(turn + step) % 4]!,
    });
  }
  INPUTS.push({ name: `scénario ${scenario}`, input: { cfg: CONFIGS[scenario % CONFIGS.length]!, steps } });
}

describe("cause d'un passage hors ligne — parité", () => {
  parityCases("offline/connectivity.reducer.cases.json", INPUTS, (input) => {
    let core = initialConnectivityCore;
    const steps = input.steps.map((step) => {
      const applied = step.linkDown === null ? applyProbe(core, step.measure, step.now, input.cfg) : applyProbe(core, step.measure, step.now, input.cfg, step.linkDown);
      core = applied.next;
      return { applied, deviceSide: isDeviceSideReason(core.reason) };
    });
    return { initial: initialConnectivityCore, steps };
  });
});
