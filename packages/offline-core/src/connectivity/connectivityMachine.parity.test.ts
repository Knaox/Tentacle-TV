/**
 * Parité de la machine de connectivité avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/connectivity/machine.rs`) :
 * l'hystérésis des sondes, la perte du lien, l'état affiché, la qualité du lien.
 */
import { describe } from "vitest";
import {
  applyLinkLost, applyProbeResult, deriveLinkQuality, deriveState, initialHysteresis, LATENCY_HYSTERESIS, SLOW_LINK_MS,
  type HysteresisConfig, type HysteresisState,
} from "./connectivityMachine";

import { parityCases } from "@tentacle-tv/core/parity";

type Step = { kind: "probe"; ok: boolean; now: number } | { kind: "linkLost"; now: number };
interface Input {
  cfg: HysteresisConfig;
  /** null : l'état initial. */
  start: HysteresisState | null;
  manual: boolean;
  steps: Step[];
}

const CONFIGS: HysteresisConfig[] = [
  { flipThreshold: 2, dwellMs: 10_000 }, { flipThreshold: 1, dwellMs: 0 }, { flipThreshold: 3, dwellMs: 2_500 }, { flipThreshold: 0, dwellMs: 0 },
  { flipThreshold: 2, dwellMs: 0 }, { flipThreshold: 1.5, dwellMs: 999.5 }, { flipThreshold: 2, dwellMs: -1 },
];
const STARTS: Array<HysteresisState | null> = [
  null, { reachable: true, streak: 0, lastFlipAt: 0 }, { reachable: false, streak: 1, lastFlipAt: 5_000 }, { reachable: true, streak: 7, lastFlipAt: 20_000 },
  { reachable: null, streak: 3, lastFlipAt: 99 }, { reachable: false, streak: 0, lastFlipAt: -1_000 },
];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (let scenario = 0; scenario < 84; scenario += 1) {
  const steps: Step[] = [];
  let now = scenario * 37;
  for (let step = 0; step < 8; step += 1) {
    const turn = scenario * 3 + step * (1 + (scenario % 4));
    now += [100, 1_200, 4_000, 9_000, 15_000][turn % 5]!;
    if (turn % 13 === 7) steps.push({ kind: "linkLost", now });
    else steps.push({ kind: "probe", ok: (turn >> (scenario % 3)) % 2 === 0, now });
  }
  INPUTS.push({
    name: `scénario ${scenario}`,
    input: { cfg: CONFIGS[scenario % CONFIGS.length]!, start: STARTS[scenario % STARTS.length]!, manual: scenario % 9 === 8, steps },
  });
}

describe("machine de connectivité — parité", () => {
  parityCases("offline/connectivity.hysteresis.cases.json", INPUTS, (input) => {
    let state = input.start ?? initialHysteresis;
    const steps = input.steps.map((step) => {
      const outcome = step.kind === "probe" ? applyProbeResult(state, step.ok, step.now, input.cfg) : applyLinkLost(state, step.now);
      state = outcome.next;
      return { outcome, shown: deriveState(input.manual, state.reachable), quality: deriveLinkQuality(state.reachable) };
    });
    return { initial: initialHysteresis, latency: LATENCY_HYSTERESIS, slowLinkMs: SLOW_LINK_MS, steps };
  });
});
