/**
 * Parité des presets de l'Allégé avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/variants/presets.rs`) : la
 * table, et l'estimation de taille.
 */
import { describe } from "vitest";
import { estimateLightSizeBytes, LIGHT_PRESETS, type LightPresetId } from "./presets";

import { parityCases } from "@tentacle-tv/core/parity";

const TICKS: Array<number | null> = [
  null, 0, -1, -36_000_000_000, 1, 9, 10_000_000, 36_000_000_000, 54_321_987_654, 72_000_000_000.5, 600_000_000, 1e18, 0.5, 13_370_000_001, 5_400_000_000, 86_400_0000000,
];
const PRESETS = ["p1080", "p720", "p480", "p360", "", "P1080"];

const INPUTS: Array<{ name: string; input: { runtimeTicks: number | null; presetId: string } }> = [];
for (const runtimeTicks of TICKS) for (const presetId of PRESETS) {
  INPUTS.push({ name: `durée ${runtimeTicks}, preset ${JSON.stringify(presetId)}`, input: { runtimeTicks, presetId } });
}

describe("presets de l'Allégé — parité", () => {
  parityCases("offline/variants.lightPresets.cases.json", INPUTS, (input) => ({
    bytes: estimateLightSizeBytes(input.runtimeTicks, input.presetId as LightPresetId),
    presets: LIGHT_PRESETS,
  }));
});
