/**
 * Parité de la fenêtre de segment avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/window.rs`) : les mêmes
 * entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ResolvedSegment, SegmentType } from "./segmentTypes";
import { findActiveSegment, isInSegmentWindow, playbackPhase } from "./segmentWindow";

interface Input {
  segments: ResolvedSegment[];
  positionMs: number;
  hasStarted: boolean;
}

const seg = (type: SegmentType, startMs: number, endMs: number, extra: Partial<ResolvedSegment> = {}): ResolvedSegment => ({
  type, startMs, endMs, source: "jellyfin", endsAtMediaEnd: false, hasContentAfter: false, ...extra,
});

const LISTS: Array<[string, ResolvedSegment[]]> = [
  ["aucun segment", []],
  ["épisode complet", [
    seg("Recap", 0, 30_000), seg("Intro", 30_000, 120_000), seg("Commercial", 600_000, 630_000),
    seg("Outro", 1_300_000, 1_380_000, { hasContentAfter: true }), seg("Preview", 1_400_000, 1_420_000),
  ]],
  ["récap collé à l'intro", [seg("Intro", 20_000, 90_000), seg("Recap", 0, 40_000)]],
  ["intro qui mord sur un générique", [seg("Outro", 60_000, 200_000), seg("Intro", 0, 90_000)]],
  ["deux génériques", [
    seg("Outro", 1_200_000, 1_290_000, { hasContentAfter: true }),
    seg("Outro", 1_320_000, 1_440_000, { endsAtMediaEnd: true, source: "frames" }),
  ]],
  ["générique sans rien derrière", [seg("Outro", 1_300_000, 1_440_000, { endsAtMediaEnd: true })]],
  ["segment plus court que la queue", [seg("Intro", 5_000, 5_800), seg("Preview", 9_000, 10_000)]],
  ["deux intros qui se chevauchent", [seg("Intro", 0, 50_000), seg("Intro", 40_000, 90_000)]],
  ["publicité et aperçu superposés", [seg("Preview", 100_000, 160_000), seg("Commercial", 120_000, 180_000)]],
];

/** Chaque bord de chaque segment, à la milliseconde près, puis loin de tout. */
function positionsFor(segments: ResolvedSegment[]): number[] {
  const out = new Set<number>([0, 500, 7_200_000]);
  for (const { startMs, endMs } of segments) {
    for (const edge of [startMs - 1, startMs, startMs + 1, endMs - 1_001, endMs - 1_000, endMs - 999, endMs - 1, endMs, endMs + 1]) {
      out.add(edge);
    }
  }
  return [...out];
}

const INPUTS: ParityInput<Input>[] = [];
for (const [name, segments] of LISTS) {
  for (const positionMs of positionsFor(segments)) {
    INPUTS.push({ name: `${name} — ${positionMs} ms`, input: { segments, positionMs, hasStarted: true } });
  }
  // Lecture pas encore démarrée : rien, où qu'on soit.
  const inside = segments[0] ? segments[0].startMs : 0;
  INPUTS.push({ name: `${name} — pas démarré`, input: { segments, positionMs: inside, hasStarted: false } });
}
INPUTS.push({ name: "position décimale dans l'intro", input: { segments: LISTS[1][1], positionMs: 118_999.5, hasStarted: true } });
INPUTS.push({ name: "position négative", input: { segments: LISTS[1][1], positionMs: -250, hasStarted: true } });

describe("fenêtre de segment — parité", () => {
  parityCases("playback/segments.window.cases.json", INPUTS, (input) => ({
    active: findActiveSegment(input.segments, input.positionMs, input.hasStarted),
    phase: playbackPhase(input.segments, input.positionMs, input.hasStarted),
    inFirst: isInSegmentWindow({ segment: input.segments[0] ?? null, positionMs: input.positionMs, hasStarted: input.hasStarted }),
  }));
});
