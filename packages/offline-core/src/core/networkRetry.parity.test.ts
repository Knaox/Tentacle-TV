/**
 * Parité des relances d'une coupure réseau avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/retry/network_retry.rs`) :
 * l'échelle des délais, et le compte des coupures d'affilée par fichier.
 */
import { describe } from "vitest";
import { NetworkRetryLadder } from "./networkRetry";
import { NETWORK_RETRY_DELAYS_MS, networkRetryDelay } from "./retry";
import type { TransferEnd } from "./transfer";

import { parityCases } from "@tentacle-tv/core/parity";

interface DelayInput {
  attempt: number;
  /** null : l'échelle par défaut. */
  delays: number[] | null;
  /** null : aucune relance immédiate (le défaut). */
  immediate: number | null;
}

const ATTEMPTS = [-3, -0.5, 0, 0.5, 1, 1.9, 2, 5, 6, 500, 1e21];
const LADDERS: Array<number[] | null> = [null, [], [10], [10, 40, 90]];
const IMMEDIATES: Array<number | null> = [null, 0, 1, 2, 2.5, -1];
const DELAY_INPUTS: Array<{ name: string; input: DelayInput }> = [];
for (const attempt of ATTEMPTS) for (const delays of LADDERS) for (const immediate of IMMEDIATES) {
  DELAY_INPUTS.push({ name: `tentative ${attempt}, échelle ${JSON.stringify(delays)}, immédiates ${immediate}`, input: { attempt, delays, immediate } });
}

interface Step {
  fileId: number;
  end: TransferEnd;
  moved: boolean;
  systemSuspended: boolean;
  nowMs: number;
  immediate: number;
}
interface LadderInput {
  delays: number[] | null;
  steps: Step[];
}

const CUT: TransferEnd = { kind: "failed", code: "network", bytesDone: 0 };
const ENDS: TransferEnd[] = [
  CUT, CUT, CUT,
  { kind: "failed", code: "network", bytesDone: 12, retryAfterMs: 120_000 },
  { kind: "failed", code: "network", bytesDone: 0, retryAfterMs: 0 },
  { kind: "failed", code: "io", bytesDone: 0 },
  { kind: "failed", code: "unexpected", bytesDone: 3, retryAfterMs: 5_000 },
  { kind: "complete", finalSize: 10 },
  { kind: "paused", bytesDone: 4 },
  { kind: "canceled" },
];
const LADDER_INPUTS: Array<{ name: string; input: LadderInput }> = [];
for (let scenario = 0; scenario < 72; scenario += 1) {
  const steps: Step[] = [];
  for (let step = 0; step < 9; step += 1) {
    const turn = scenario * 7 + step * (1 + (scenario % 5));
    steps.push({
      fileId: scenario % 3 === 0 ? 1 : 1 + (turn % 2),
      end: ENDS[turn % (scenario % 4 === 0 ? 3 : ENDS.length)]!,
      moved: turn % 5 === 4,
      systemSuspended: turn % 11 === 10,
      nowMs: 1_000 * (step + 1) + scenario,
      immediate: scenario % 6 === 5 ? 2 : 0,
    });
  }
  LADDER_INPUTS.push({ name: `scénario ${scenario}`, input: { delays: LADDERS[scenario % LADDERS.length]!, steps } });
}

describe("relances d'une coupure réseau — parité", () => {
  parityCases("offline/retry.networkRetryDelay.cases.json", DELAY_INPUTS, (input) => ({
    delay: networkRetryDelay(input.attempt, input.delays ?? undefined, input.immediate ?? undefined),
    defaultLadder: NETWORK_RETRY_DELAYS_MS,
  }));
  parityCases("offline/retry.networkLadder.cases.json", LADDER_INPUTS, (input) => {
    let immediate = 0;
    const ladder = new NetworkRetryLadder(input.delays ?? undefined, () => immediate);
    return input.steps.map((step) => {
      immediate = step.immediate;
      return ladder.dueAt(step.fileId, step.end, { moved: step.moved, systemSuspended: step.systemSuspended, nowMs: step.nowMs });
    });
  });
});
