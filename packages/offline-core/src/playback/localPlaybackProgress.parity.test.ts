/**
 * Parité de la progression d'une lecture locale avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/local_playback/progress.rs`) :
 * la position, le seuil « vu » borné, l'état.
 */
import { describe } from "vitest";
import { DEFAULT_WATCHED_THRESHOLD, localPlaybackState, watchedThreshold } from "./localPlaybackProgress";

import { parityCases } from "@tentacle-tv/core/parity";

const SECONDS = [0, -1, 0.5, 59.999_999_9, 1_296, 1_295.999, 1_300, 1_368, 1_440, 1e7, 0.30000000000000004, 1e-8];
const DURATIONS = [0, -5, 1_440, 1e-9, 0.5, 5_400.25];
const THRESHOLDS: Array<number | null> = [null, 90, 0, -1, 100, 100.5, 50, 0.0001, 95.5];

const INPUTS: Array<{ name: string; input: { seconds: number; durationSeconds: number; thresholdPct: number | null } }> = [];
for (const seconds of SECONDS) for (const durationSeconds of DURATIONS) for (const thresholdPct of THRESHOLDS) {
  INPUTS.push({ name: `${seconds} s sur ${durationSeconds} s, seuil ${thresholdPct}`, input: { seconds, durationSeconds, thresholdPct } });
}

describe("progression d'une lecture locale — parité", () => {
  parityCases("offline/localPlayback.progress.cases.json", INPUTS, (input) => ({
    state: localPlaybackState(input.seconds, input.durationSeconds, input.thresholdPct as unknown as number),
    threshold: watchedThreshold(input.thresholdPct ?? undefined),
    defaultThreshold: DEFAULT_WATCHED_THRESHOLD,
  }));
});
