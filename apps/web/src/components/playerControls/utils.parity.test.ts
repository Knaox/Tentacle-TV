/**
 * Parité de l'HORLOGE D'UN MÉDIA avec le cœur Rust (`core/crates/tentacle-core/src/text/clock.rs`
 * › `media_clock`) — cas communs `core/parity/text/mediaClock.cases.json`. La règle est celle du
 * lecteur du web (`formatDuration`), que le bureau, la TV et le mobile avaient recopiée (audit H-10).
 * `NaN` et les infinis s'écrivent `null` en JSON : le Rust relit `null` comme `NaN`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { formatDuration } from "./utils";

const SECONDS: Array<number | null> = [
  0, 0.4, 0.999, 1, 4.9, 9, 10, 59, 59.99, 60, 61, 247.999, 599, 600, 3599, 3599.9, 3600, 3601, 3660,
  3909, 36_000, 86_399, 86_400, 359_999, 360_000, 1_000_000,
  // Ce qu'un lecteur reçoit avant de connaître la durée, ou d'un flux illisible.
  -0.5, -1, -3600, null,
];

const named = (inputs: Array<number | null>): ParityInput<number | null>[] =>
  inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

describe("horloge d'un média — parité", () => {
  parityCases("text/mediaClock.cases.json", named(SECONDS), (seconds) => formatDuration(seconds ?? Number.NaN));
});
