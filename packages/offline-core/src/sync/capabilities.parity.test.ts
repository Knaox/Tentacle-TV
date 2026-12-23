/**
 * Parité de la lecture des droits de mise de côté avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/sync/capabilities.rs`).
 */
import { describe } from "vitest";
import { DEFAULT_LIGHT_PRESETS, NO_CAPABILITIES, parseCapabilities } from "./capabilities";

import { parityCases } from "@tentacle-tv/core/parity";

const ABSENT = Symbol("absent");
type Field = unknown;
const DOWNLOADS: Field[] = [true, false, "true", ABSENT];
const LIGHT: Field[] = [true, false, ABSENT, null];
const REMUX: Field[] = [ABSENT, true, false, null];
const AUDIO: Field[] = [ABSENT, true, false, "x"];
const PRESETS: Field[] = [ABSENT, ["pmax"], [], ["p1080", 5, null, "p720", ["p480"]], "p1080", null, { 0: "p1080" }];

const INPUTS: Array<{ name: string; input: { raw?: unknown } }> = [];
DOWNLOADS.forEach((downloads, d) => LIGHT.forEach((lightDownloads, l) => REMUX.forEach((remuxDownloads, r) => AUDIO.forEach((audioConversion, a) => {
  const fields: Record<string, Field> = { downloads, lightDownloads, remuxDownloads, audioConversion, lightPresets: PRESETS[(d + l + r + a) % PRESETS.length] };
  const raw = Object.fromEntries(Object.entries(fields).filter(([, value]) => value !== ABSENT));
  INPUTS.push({ name: JSON.stringify(raw), input: { raw } });
}))));
for (const raw of [null, true, 5, "x", [], [{ downloads: true }], {}, { DOWNLOADS: true }, { downloads: true, autre: 1 }]) {
  INPUTS.push({ name: `hors gabarit ${JSON.stringify(raw)}`, input: { raw } });
}
INPUTS.push({ name: "rien du tout", input: {} });

describe("droits de mise de côté — parité", () => {
  parityCases("offline/sync.capabilities.cases.json", INPUTS, (input) => ({
    capabilities: parseCapabilities(input.raw),
    none: NO_CAPABILITIES,
    defaultPresets: DEFAULT_LIGHT_PRESETS,
  }));
});
