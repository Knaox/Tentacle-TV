/**
 * Parité de l'arithmétique de la reprise planifiée avec le cœur Rust
 * (`core/crates/tentacle-core/src/watch_together/schedule.rs`) — cas communs
 * `core/parity/watch_together/schedule.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  computePlayDelayMs, hardSeekProgress, isFutureAnchor, needsPreseek, needsStartCorrection, pendingIntentUntil,
  updatePlayLatency, updateSeekLatency, type HardSeekWatch,
} from "./groupSchedule";

type Anchor = { paused: boolean; positionTicks: number; stateAtServerTime: number };
type Input =
  | { rule: "isFutureAnchor"; anchor: Anchor; serverNow: number }
  | { rule: "playDelay"; anchorServerTime: number; serverNow: number; playLatencyMs: number | null }
  | { rule: "pendingUntil"; now: number; rttMs: number | null }
  | { rule: "playLatency"; previous: number | null; measuredMs: number }
  | { rule: "needsPreseek"; positionS: number; targetS: number; toleranceS: number | null }
  | { rule: "seekLatency"; previous: number | null; measuredS: number }
  | { rule: "startCorrection"; behindS: number }
  | { rule: "hardSeek"; watch: HardSeekWatch; posS: number; now: number };

const T = 1_794_000_000_000;
const INPUTS: ParityInput<Input>[] = [];
const add = (name: string, input: Input) => INPUTS.push({ name, input });

for (const paused of [true, false]) {
  for (const delta of [-500, -1, 0, 1, 180, 900]) {
    add(`ancre ${paused ? "en pause" : "en lecture"}, ${delta} ms devant`, {
      rule: "isFutureAnchor", anchor: { paused, positionTicks: 70_000_000, stateAtServerTime: T + delta }, serverNow: T,
    });
  }
}
for (const [lead, latency] of [[180, null], [180, 40], [900, 300], [30, 120], [0, 0], [-50, null], [412.5, 12.25]] as const) {
  add(`délai de lecture : reprise dans ${lead} ms, latence ${latency}`, {
    rule: "playDelay", anchorServerTime: T + lead, serverNow: T, playLatencyMs: latency,
  });
}
for (const rtt of [null, 0, 40, 749, 750, 751, 2_000, 33.5]) {
  add(`intent en vol, aller-retour ${rtt}`, { rule: "pendingUntil", now: T, rttMs: rtt });
}
for (const previous of [null, 0, 37, 120, 300]) {
  for (const measured of [-20, 0, 12.4, 12.5, 88, 299.6, 300, 4_000]) {
    add(`latence de démarrage : avant ${previous}, mesurée ${measured}`, { rule: "playLatency", previous, measuredMs: measured });
  }
}
for (const [pos, target, tol] of [
  [10, 10, null], [10.04, 10, null], [10.041, 10, null], [9.95, 10, null], [10.09, 10, 0.1], [10.11, 10, 0.1], [0, 276, 0.1],
] as const) {
  add(`pré-calage : ${pos} → ${target}, tolérance ${tol}`, { rule: "needsPreseek", positionS: pos, targetS: target, toleranceS: tol });
}
for (const previous of [null, 0.05, 0.25, 1.5]) {
  for (const measured of [0, 0.049, 0.05, 0.31, 1.5, 9]) {
    add(`latence de seek : avant ${previous}, mesurée ${measured}`, { rule: "seekLatency", previous, measuredS: measured });
  }
}
for (const behind of [-2, -0.251, -0.25, -0.1, 0, 0.25, 0.2500001, 1]) {
  add(`départ décalé de ${behind} s`, { rule: "startCorrection", behindS: behind });
}
for (const [lastPos, pos, elapsed] of [
  [null, 100, 200], [99.5, 99.5, 400], [99.4, 99.6, 600], [99.6, 99.61, 800], [99.3, 99.49, 800], [99.3, 99.5, 800],
  [100.2, 100.4, 1_200], [50, 50, 5_000], [50, 50, 5_001], [50, 50.5, 9_000], [null, 100, 5_001],
] as const) {
  add(`seek dur vers 100 : ${lastPos} → ${pos} après ${elapsed} ms`, {
    rule: "hardSeek", watch: { at: T, targetS: 100, lastPosS: lastPos }, posS: pos, now: T + elapsed,
  });
}

describe("reprise planifiée — parité", () => {
  parityCases("watch_together/schedule.cases.json", INPUTS, (input) => {
    switch (input.rule) {
      case "isFutureAnchor": return isFutureAnchor(input.anchor, input.serverNow);
      case "playDelay": return computePlayDelayMs(input.anchorServerTime, input.serverNow, input.playLatencyMs);
      case "pendingUntil": return pendingIntentUntil(input.now, input.rttMs);
      case "playLatency": return updatePlayLatency(input.previous, input.measuredMs);
      case "needsPreseek": return needsPreseek(input.positionS, input.targetS, input.toleranceS ?? undefined);
      case "seekLatency": return updateSeekLatency(input.previous, input.measuredS);
      case "startCorrection": return needsStartCorrection(input.behindS);
      case "hardSeek": return hardSeekProgress(input.watch, input.posS, input.now);
    }
  });
});
