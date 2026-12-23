/**
 * Parité de `safePositionTicks` avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/reports.rs`) : les mêmes
 * entrées, les mêmes réponses — cas communs
 * `core/parity/playback/tracking.positionTicks.cases.json`.
 */
import { describe } from "vitest";
import { safePositionTicks } from "./playbackTransport";

import { parityCases } from "@tentacle-tv/core/parity";

/** Ce qui ne tient pas en JSON voyage par son nom. */
type Seconds = number | "NaN" | "Infinity" | "-Infinity";
const numberOf = (seconds: Seconds): number => (typeof seconds === "number" ? seconds : Number(seconds));

const SECONDS: Seconds[] = [
  0, 1, 100, 1826, 7314, 0.5, 0.00000009, 0.0000001, 0.00000019, 1826.123456789, 12.3456789, 86_400, 1e9, 1e300,
  -0.00000001, -1, -1826, "NaN", "Infinity", "-Infinity", 0.1 + 0.2, 4.35, 1.005, 59.99999999,
];

describe("position en ticks — parité", () => {
  parityCases("playback/tracking.positionTicks.cases.json", SECONDS.map((seconds) => ({ name: `${seconds} s`, input: seconds })), (seconds) =>
    safePositionTicks(numberOf(seconds)));
});
