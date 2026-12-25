/**
 * Parité du DÉLAI de l'aperçu avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/trailers.rs`) — cas communs
 * `core/parity/discovery/*.cases.json`, posés au cœur par la porte.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  parseTrailerPreviewDelay, trailerPreviewTimingFor, WEB_TRAILER_PREVIEW_PACE, type TrailerPreviewDelay,
  type TrailerPreviewPace,
} from "./previewDelay";
import type { TrailerPreviewTiming } from "./previewTiming";

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

const TV_CHOICES: TrailerPreviewDelay[] = [800, 1200, 2000];
const RAW: unknown[] = [
  500, 800, 1200, 2000, 600, 0, -800, "500", " 1200 ", "2000.0", "8e2", "0x320", "", "   ", "vite", "800ms", null, undefined, true, [800],
  { ms: 800 }, 800.5, "1200\n",
];

describe("délai de l'aperçu — parité", () => {
  parityCases(
    "discovery/parseTrailerPreviewDelay.cases.json",
    named<{ raw: unknown; choices?: TrailerPreviewDelay[] }>([
      ...RAW.map((raw) => ({ raw })),
      { raw: 500, choices: TV_CHOICES }, { raw: "500", choices: TV_CHOICES }, { raw: 1200, choices: TV_CHOICES }, { raw: "2000", choices: TV_CHOICES },
    ]),
    ({ raw, choices }) => parseTrailerPreviewDelay(raw, choices),
  );
  parityCases(
    "discovery/trailerPreviewTimingFor.cases.json",
    named<{ base: Record<string, number>; delayMs: number; pace: TrailerPreviewPace }>([
      { base: { intentMs: 1, revealMs: 2, intentStillMs: 120 }, delayMs: 800, pace: WEB_TRAILER_PREVIEW_PACE },
      { base: { intentMs: 1, revealMs: 2 }, delayMs: 500, pace: WEB_TRAILER_PREVIEW_PACE },
      { base: { intentMs: 1, revealMs: 2 }, delayMs: 2000, pace: WEB_TRAILER_PREVIEW_PACE },
      { base: { intentMs: 1, revealMs: 2 }, delayMs: 650, pace: WEB_TRAILER_PREVIEW_PACE },
      { base: { intentMs: 1, revealMs: 2 }, delayMs: 800, pace: { floorMs: 450, leadMs: 350 } },
      { base: { intentMs: 1, revealMs: 2 }, delayMs: 500, pace: { floorMs: 900, leadMs: 100 } },
      { base: { intentMs: 1, revealMs: 2, graceMs: 30 }, delayMs: 1200, pace: { floorMs: 450, leadMs: 2000 } },
    ]),
    ({ base, delayMs, pace }) => trailerPreviewTimingFor(base as unknown as TrailerPreviewTiming, delayMs, pace),
  );
});
