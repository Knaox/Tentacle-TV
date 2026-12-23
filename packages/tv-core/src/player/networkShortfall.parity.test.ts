/**
 * Parité du réseau mesuré face au besoin du flux avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/network_shortfall.rs`) — cas
 * communs `core/parity/playback/device.networkShortfall.cases.json`.
 */
import { describe } from "vitest";
import { networkShortfall } from "./networkShortfall";

import { parityCases } from "@tentacle-tv/core/parity";

/** Un débit : absent, nul, négatif, puis du plus mince au plus large — et deux voisins au demi-bit près. */
const RATES: Array<number | null> = [null, 0, -1, 1, 999_999.5, 1_000_000, 4_384_000, 8_000_000, 8_000_000.5, 20_000_000, 1e12];

const INPUTS: Array<{ name: string; input: { measuredBps: number | null; neededBps: number | null } }> = [];
for (const measuredBps of RATES) {
  for (const neededBps of RATES) INPUTS.push({ name: `mesuré ${measuredBps ?? "absent"} · besoin ${neededBps ?? "inconnu"}`, input: { measuredBps, neededBps } });
}

describe("réseau mesuré — parité", () => {
  parityCases("playback/device.networkShortfall.cases.json", INPUTS, ({ measuredBps, neededBps }) => networkShortfall(measuredBps, neededBps));
});
