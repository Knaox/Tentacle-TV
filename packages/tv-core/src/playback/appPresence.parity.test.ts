/**
 * Parité de la présence de l'application avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/app_presence.rs`) — cas
 * communs `core/parity/playback/tracking.appPresence.*`.
 */
import { describe } from "vitest";
import { presenceOf, presenceStep, type AppPresence } from "./appPresence";

import { parityCases } from "@tentacle-tv/core/parity";

const PRESENCES: AppPresence[] = ["active", "inactive", "background"];
const STATES = ["active", "inactive", "background", "unknown", "extension", "", "Active", "BACKGROUND", " active", "active ", "foreground", "null"];

const STEP_INPUTS: Array<{ name: string; input: { from: AppPresence; to: AppPresence } }> = [];
for (const from of PRESENCES) {
  for (const to of PRESENCES) STEP_INPUTS.push({ name: `${from} → ${to}`, input: { from, to } });
}

describe("présence de l'application — parité", () => {
  parityCases("playback/tracking.appPresence.step.cases.json", STEP_INPUTS, (input) => presenceStep(input.from, input.to));
  parityCases("playback/tracking.appPresence.state.cases.json", STATES.map((state) => ({ name: JSON.stringify(state), input: state })), presenceOf);
});
