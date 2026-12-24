/**
 * Parité de la barre qui avance seule avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/live/live_bar.rs`) : son départ virtuel.
 */
import { describe } from "vitest";
import { liveBarStartMs } from "./liveBar";
import type { LiveTransferPhase } from "./liveTransfer";

import { parityCases } from "@tentacle-tv/core/parity";

const NOW = 1_700_000_000_000;
const PHASES: LiveTransferPhase[] = ["transferring", "estimating", "finalizing", "waitingWifi", "waitingNetwork"];
const PERCENTS: Array<number | null> = [null, 0, 1, 25, 50, 99, 100, 101, -5, 33.3];
const ENDS: Array<number | null> = [null, NOW + 60_000, NOW, NOW - 1, NOW + 90_000.5, NOW + 1, NOW + 7_200_000];

const INPUTS: Array<{ name: string; input: { phase: LiveTransferPhase; percent: number | null; endsAtMs: number | null; nowMs: number } }> = [];
for (const phase of PHASES) for (const percent of PERCENTS) for (const endsAtMs of ENDS) {
  INPUTS.push({ name: `${phase}, ${percent} %, fin ${endsAtMs}`, input: { phase, percent, endsAtMs, nowMs: NOW } });
}

describe("barre de l'activité en direct — parité", () => {
  parityCases("offline/live.bar.cases.json", INPUTS, (input) => liveBarStartMs(input, input.nowMs));
});
