/**
 * Parité de la retenue de la plateforme avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/retry/engine_hold.rs`) : la
 * suite des fins d'essai, des oublis et des recalculs, et ce qui est notifié.
 */
import { describe } from "vitest";
import type { DatabaseHandle } from "./adapters";
import { HoldTracker, IDLE_HOLD, type HoldState } from "./engineHold";
import type { TransferEnd } from "./transfer";

import { parityCases } from "@tentacle-tv/core/parity";

type Step =
  | { op: "end"; fileId: number; end: TransferEnd }
  | { op: "forget"; fileId: number }
  | { op: "update"; transferring: boolean; awaitingRetry: boolean };

const ENDS: TransferEnd[] = [
  { kind: "failed", code: "network", bytesDone: 0, retryAfterMs: 1_800_000 },
  { kind: "failed", code: "network", bytesDone: 0 },
  { kind: "failed", code: "io", bytesDone: 0, retryAfterMs: 5 },
  { kind: "complete", finalSize: 3 },
  { kind: "paused", bytesDone: 1 },
  { kind: "failed", code: "network", bytesDone: 9, retryAfterMs: 0 },
];

const INPUTS: Array<{ name: string; input: { steps: Step[] } }> = [];
for (let scenario = 0; scenario < 96; scenario += 1) {
  const steps: Step[] = [];
  for (let step = 0; step < 10; step += 1) {
    const turn = scenario * 5 + step * (1 + (scenario % 7));
    const fileId = 1 + (turn % 3);
    if (turn % 4 === 0) steps.push({ op: "end", fileId, end: ENDS[(turn >> 2) % ENDS.length]! });
    else if (turn % 9 === 5) steps.push({ op: "forget", fileId });
    else steps.push({ op: "update", transferring: turn % 3 === 1, awaitingRetry: (turn + scenario) % 5 !== 0 });
  }
  INPUTS.push({ name: `scénario ${scenario}`, input: { steps } });
}

describe("retenue de la plateforme — parité", () => {
  parityCases("offline/retry.engineHold.cases.json", INPUTS, (input) => {
    let awaitingRetry = false;
    // La seule lecture de la base : « une relance est-elle programmée ? » (`nextRetryDueAt`).
    const db = { prepare: () => ({ get: () => ({ due: awaitingRetry ? 1 : null }) }) } as unknown as DatabaseHandle;
    const notified: HoldState[] = [];
    const tracker = new HoldTracker(db, (state) => notified.push(state));
    const initial = tracker.current();
    const after = input.steps.map((step) => {
      const before = notified.length;
      if (step.op === "end") tracker.noteEnd(step.fileId, step.end);
      else if (step.op === "forget") tracker.forget(step.fileId);
      else {
        awaitingRetry = step.awaitingRetry;
        tracker.update(step.transferring);
      }
      return { state: tracker.current(), notified: notified.length > before ? notified[notified.length - 1]! : null };
    });
    return { initial, idle: IDLE_HOLD, after };
  });
});
