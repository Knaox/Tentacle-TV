/**
 * Parité du lissage du compte à rebours avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/live/live_estimate.rs`) : la
 * fin lissée d'échantillon en échantillon, et ce qui mérite d'être publié.
 */
import { describe } from "vitest";
import {
  LIVE_ESTIMATE_TAU_MS, LIVE_PUBLISH_MIN_SHIFT_MS, LIVE_PUBLISH_SHIFT_RATIO, nextLiveEstimate, shouldPublishEstimate, type LiveEstimate,
} from "./liveEstimate";

import { parityCases } from "@tentacle-tv/core/parity";

/** Un flottant calculé s'écrit en texte : le Rust le compare au chiffre près (`parity_exact.rs`). */
const exact = <T>(value: T): unknown =>
  JSON.parse(JSON.stringify(value), (_key, item: unknown) => (typeof item === "number" && !Number.isInteger(item) ? `f64:${item}` : item));

const NOW = 1_700_000_000_000;
interface Step {
  rawEtaMs: number | null;
  nowMs: number;
}
interface Input {
  /** null : la constante de temps par défaut. */
  tauMs: number | null;
  steps: Step[];
}

const ETAS: Array<number | null> = [600_000, 540_000, 720_000, 480_000.5, null, 30_000, 0, -1, 5_400_000, 12_345.678, 900, 61_000];
const GAPS = [1_000, 2_000, 500, 5_000, 20_000, 60_000, 0, 137, 1_000.25];
const TAUS: Array<number | null> = [null, 5_000, 60_000, 1];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (let scenario = 0; scenario < 90; scenario += 1) {
  const steps: Step[] = [];
  let nowMs = NOW + scenario * 3_601;
  for (let step = 0; step < 8; step += 1) {
    const turn = scenario * 5 + step * (1 + (scenario % 7));
    // Une horloge qui recule parfois (changement d'heure) ne doit rien casser.
    nowMs += turn % 23 === 22 ? -3_000 : GAPS[turn % GAPS.length]!;
    steps.push({ rawEtaMs: ETAS[(turn + (scenario >> 1)) % ETAS.length]!, nowMs });
  }
  INPUTS.push({ name: `scénario ${scenario}`, input: { tauMs: TAUS[scenario % TAUS.length]!, steps } });
}

const ENDS: Array<number | null> = [null, NOW + 60_000, NOW + 89_999, NOW + 90_000, NOW + 600_000, NOW + 660_000, NOW + 659_999.5, NOW - 5_000, NOW + 30_000, NOW + 3_600_000];
const PUBLISH_INPUTS: Array<{ name: string; input: { shown: number | null; next: number | null; nowMs: number } }> = [];
for (const shown of ENDS) for (const next of ENDS) for (const nowMs of [NOW, NOW + 45_000]) {
  PUBLISH_INPUTS.push({ name: `affichée ${shown}, suivante ${next}, à ${nowMs}`, input: { shown, next, nowMs } });
}

describe("lissage du compte à rebours — parité", () => {
  parityCases("offline/live.estimate.cases.json", INPUTS, (input) => {
    let estimate: LiveEstimate | null = null;
    let shown: number | null = null;
    return exact(input.steps.map((step) => {
      estimate = input.tauMs === null ? nextLiveEstimate(estimate, step.rawEtaMs, step.nowMs) : nextLiveEstimate(estimate, step.rawEtaMs, step.nowMs, input.tauMs);
      const next = estimate?.endsAtMs ?? null;
      const publish = shouldPublishEstimate(shown, next, step.nowMs);
      if (publish) shown = next;
      return { estimate, publish };
    }));
  });
  parityCases("offline/live.publish.cases.json", PUBLISH_INPUTS, (input) => ({
    publish: shouldPublishEstimate(input.shown, input.next, input.nowMs),
    constants: [LIVE_ESTIMATE_TAU_MS, LIVE_PUBLISH_MIN_SHIFT_MS, LIVE_PUBLISH_SHIFT_RATIO],
  }));
});
