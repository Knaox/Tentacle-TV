/**
 * Parité de l'attente du focus tenu avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/trailers.rs`,
 * `preview_session_dwell_left`) — cas communs
 * `core/parity/discovery/previewSessionDwellLeft.cases.json`, posés par la porte.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { previewSessionDwellLeft } from "./trailerPreviewDwell";

const INPUTS: ParityInput<{ since: number; now: number }>[] = [
  { since: 1000, now: 1000 }, { since: 1000, now: 1100 }, { since: 1000, now: 1250 }, { since: 1000, now: 1900 },
  { since: 1000, now: 900 }, { since: 0.5, now: 100.25 },
].map((input, index) => ({ name: `cas ${index + 1}`, input }));

describe("attente du focus tenu — parité", () => {
  parityCases("discovery/previewSessionDwellLeft.cases.json", INPUTS, ({ since, now }) => previewSessionDwellLeft(since, now));
});
