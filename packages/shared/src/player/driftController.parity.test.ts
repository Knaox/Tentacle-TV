/**
 * Parité de la correction de dérive avec le cœur Rust
 * (`core/crates/tentacle-core/src/watch_together/drift.rs`) — cas communs
 * `core/parity/watch_together/drift.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  WT_DRIFT_ENGAGE_MPV_S, WT_DRIFT_ENGAGE_WEB_S, WT_DRIFT_SETTLE_MPV_S, WT_DRIFT_SETTLE_WEB_S,
} from "../types/watchTogether";
import { decideDrift, type DriftInput } from "./driftController";

const DRIFTS = [
  0, 0.001, 0.0079, 0.008, 0.0081, 0.0249, 0.025, 0.0251, 0.0399, 0.04, 0.0401, 0.0449, 0.045, 0.0451, 0.06, 0.0749,
  0.075, 0.0751, 0.1, 0.1425, 0.15, 0.1501, 0.2, 0.5, 1.4999, 1.5, 1.5001, 3, 42,
];
const ZONES = [
  { label: "web", engageS: WT_DRIFT_ENGAGE_WEB_S, settleS: WT_DRIFT_SETTLE_WEB_S },
  { label: "mpv", engageS: WT_DRIFT_ENGAGE_MPV_S, settleS: WT_DRIFT_SETTLE_MPV_S },
];

const INPUTS: ParityInput<DriftInput>[] = [];
for (const zone of ZONES) {
  for (const magnitude of DRIFTS) {
    for (const sign of [1, -1]) {
      if (magnitude === 0 && sign === -1) continue;
      const driftS = magnitude * sign;
      for (const [paused, currentRate, correctingForMs] of [
        [false, 1, null], [false, 0.985, 4_000], [false, 1.05, 15_000], [false, 0.95, 15_001], [true, 1, null], [true, 1.02, 900],
      ] as const) {
        INPUTS.push({
          name: `${zone.label}, dérive ${driftS} s, ${paused ? "pause" : "lecture"}, vitesse ${currentRate}, douceur ${correctingForMs}`,
          input: { driftS, paused, currentRate, engageS: zone.engageS, settleS: zone.settleS, correctingForMs },
        });
      }
    }
  }
}

describe("correction de dérive — parité", () => {
  parityCases("watch_together/drift.cases.json", INPUTS, decideDrift);
});
