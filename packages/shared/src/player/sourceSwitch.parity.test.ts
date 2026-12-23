/**
 * Parité du changement de source avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/quality/source_switch.rs`) :
 * l'indicateur du geste, tant que la source posée est encore celle d'avant.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { SOURCE_SWITCH_TIMEOUT_MS, beginSourceSwitch, sourceSwitchPending, type SourceSwitch } from "./sourceSwitch";

const SOURCES = [null, "http://jf.test/Videos/a/stream?Static=true", "http://jf.test/Videos/a/master.m3u8?MaxHeight=720", ""];
const SWITCHES: Array<SourceSwitch | null> = [null, ...SOURCES.map((fromSrc) => ({ fromSrc, at: 1000 }))];
const NOWS = [0, 1000, 20_999, 21_000, 21_001, 21_000.5, 1e9];

const PENDING_INPUTS: ParityInput<{ switch: SourceSwitch | null; currentSrc: string | null; now: number }>[] = [];
for (const sw of SWITCHES) {
  for (const currentSrc of SOURCES) {
    for (const now of NOWS) {
      PENDING_INPUTS.push({ name: `${JSON.stringify(sw)} · posée ${JSON.stringify(currentSrc)} · à ${now}`, input: { switch: sw, currentSrc, now } });
    }
  }
}

const BEGIN_INPUTS: ParityInput<{ currentSrc: string | null; now: number }>[] = [];
for (const currentSrc of SOURCES) {
  for (const now of [0, 1234.5]) BEGIN_INPUTS.push({ name: `${JSON.stringify(currentSrc)} · à ${now}`, input: { currentSrc, now } });
}

describe("changement de source — parité", () => {
  parityCases("playback/quality.sourceSwitchPending.cases.json", PENDING_INPUTS, (input) =>
    sourceSwitchPending(input.switch, input.currentSrc, input.now));

  parityCases("playback/quality.sourceSwitchBegin.cases.json", BEGIN_INPUTS, ({ currentSrc, now }) => ({
    switch: beginSourceSwitch(currentSrc, now), timeoutMs: SOURCE_SWITCH_TIMEOUT_MS,
  }));
});
