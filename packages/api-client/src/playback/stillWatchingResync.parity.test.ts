/**
 * Parité de la relecture du réglage « Vous regardez encore ? » avec le cœur
 * Rust (`core/crates/tentacle-core/src/playback/still_watching/resync.rs`) —
 * cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { shouldResyncStillWatching, STILL_WATCHING_RESYNC_MIN_INTERVAL_MS } from "./stillWatchingResync";

import { parityCases } from "@tentacle-tv/core/parity";

type Input = Parameters<typeof shouldResyncStillWatching>[0];

/** Depuis la dernière relecture : à l'instant, juste avant et à la demi-minute, bien après, horloge qui recule. */
const ELAPSED = [0, 1, 1_000, STILL_WATCHING_RESYNC_MIN_INTERVAL_MS - 1, STILL_WATCHING_RESYNC_MIN_INTERVAL_MS - 0.5, STILL_WATCHING_RESYNC_MIN_INTERVAL_MS, STILL_WATCHING_RESYNC_MIN_INTERVAL_MS + 1, 3_600_000, -1, -60_000];
/** La dernière relecture : jamais (0), une heure quelconque, une heure fractionnaire. */
const LAST = [0, 1_000, 1_792_094_400_000, 1_234.5];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const supported of [false, true]) {
  for (const lastResyncAt of LAST) {
    for (const elapsed of ELAPSED) {
      INPUTS.push({
        name: `${supported ? "prouvé" : "pas prouvé"}, relu à ${lastResyncAt}, ${elapsed} ms plus tard`,
        input: { supported, lastResyncAt, now: lastResyncAt + elapsed },
      });
    }
  }
}

describe("relecture du réglage « Vous regardez encore ? » — parité", () => {
  parityCases("playback/stillWatching.resync.cases.json", INPUTS, shouldResyncStillWatching);
});
