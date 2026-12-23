/**
 * Parité de la mesure du débit rattachée au titre avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/plan/item_bitrate.rs`). La règle
 * est asynchrone et tient un état de module : chaque cas est une SUITE de
 * demandes, jouée d'abord ici (résultats calculés avant le harnais).
 */
import { describe, vi } from "vitest";
import type { JellyfinClient } from "../jellyfin";

import { parityCases } from "@tentacle-tv/core/parity";

interface Step { itemId: string; cached: number | null; fresh: number | null | "timeout" }
interface StepResult { pendingBefore: boolean; remeasured: boolean; bitrate: number | null; pendingAfter: boolean }

let cached: number | null = null;
let fresh: Step["fresh"] = null;
let remeasureCalls = 0;
vi.mock("./bitrateMeasure", () => ({
  cachedBitrate: () => cached,
  remeasureBitrate: () => {
    remeasureCalls += 1;
    return fresh === "timeout" ? new Promise<never>(() => {}) : Promise.resolve(fresh);
  },
}));
const { bitrateForItem, bitratePendingFor, resetItemBitrateForTests } = await import("./itemBitrate");

async function play(steps: Step[]): Promise<StepResult[]> {
  resetItemBitrateForTests();
  const results: StepResult[] = [];
  for (const step of steps) {
    cached = step.cached;
    fresh = step.fresh;
    const before = remeasureCalls;
    const pendingBefore = bitratePendingFor(step.itemId);
    // Un délai court : une mesure qui ne répond pas retombe sur l'ancienne.
    const bitrate = await bitrateForItem({} as JellyfinClient, step.itemId, {}, 5);
    results.push({ pendingBefore, remeasured: remeasureCalls > before, bitrate, pendingAfter: bitratePendingFor(step.itemId) });
  }
  return results;
}

const HOME = 5_000_000;
const FRESH: Array<Step["fresh"]> = [40_000_000, null, "timeout", 0, 2_000_000.5];
const CACHED: Array<number | null> = [HOME, null, 0];
const ORDERS = [["ep1"], ["ep1", "ep1"], ["ep1", "ep2"], ["ep1", "ep2", "ep2"], ["ep1", "ep2", "ep1"], ["ep1", "ep2", "ep3", "ep1"], ["", "ep1"], ["ep1", ""]];
const SEQUENCES: Array<{ name: string; input: Step[] }> = [];
ORDERS.forEach((order, orderIndex) => {
  FRESH.forEach((freshValue, freshIndex) => {
    const steps = order.map((itemId, stepIndex) => ({
      itemId, cached: CACHED[(orderIndex + freshIndex + stepIndex) % CACHED.length], fresh: FRESH[(freshIndex + stepIndex) % FRESH.length],
    }));
    SEQUENCES.push({ name: `${order.join(" → ") || "(vide)"} · mesure ${JSON.stringify(freshValue)}`, input: steps });
  });
});

const played = new Map<Step[], StepResult[]>();
for (const sequence of SEQUENCES) played.set(sequence.input, await play(sequence.input));

describe("mesure du débit par titre — parité", () => {
  parityCases("playback/itemBitrate.cases.json", SEQUENCES, (steps) => played.get(steps) ?? []);
});
