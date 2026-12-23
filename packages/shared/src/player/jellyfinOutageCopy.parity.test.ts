/**
 * Parité des mots du bandeau de panne avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/outage_copy.rs`) : chaque
 * état, panne courte ou longue — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { JellyfinHealthState } from "../types/sessionChannelMessages";
import { jellyfinOutageCopy, outageNoticeDurationMs, outageNoticeOccasion } from "./jellyfinOutageCopy";

interface Input {
  state: JellyfinHealthState;
  long: boolean;
}

const STATES: JellyfinHealthState[] = ["up", "restarting", "shutting-down", "down", "starting"];

const INPUTS: ParityInput<Input>[] = [];
for (const state of STATES) {
  for (const long of [false, true]) INPUTS.push({ name: `${state}, ${long ? "longue" : "courte"}`, input: { state, long } });
}

describe("bandeau d'une panne de Jellyfin — parité", () => {
  parityCases("playback/recovery.outageCopy.cases.json", INPUTS, (input) => ({
    copy: jellyfinOutageCopy(input.state, input.long),
    occasion: outageNoticeOccasion(input.state, input.long),
    durationMs: outageNoticeDurationMs(input.long),
  }));
});
