/**
 * Parité du contrat des segments avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/types.rs`) : les mêmes
 * entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  emptyPlaybackSegments, findSegment, findSegments, isSegmentType, minCredibleOutroMs,
  parsePlaybackSegmentsResponse, type ResolvedSegment, type SegmentType,
} from "./segmentTypes";

/** Ce que voit la règle est ce que lit Rust : l'entrée passe par JSON. */
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;
/** NaN et les infinis ne tiennent pas en JSON : mis à plat en chaînes, des deux côtés. */
const flat = (value: number): number | string => (Number.isFinite(value) ? value : String(value));
const label = (value: unknown): string => JSON.stringify(value) ?? "absent";

const SEGMENT = { type: "Intro", startMs: 1_000, endMs: 90_000, source: "jellyfin", endsAtMediaEnd: false, hasContentAfter: true };
const OUTRO = { type: "Outro", startMs: 1_300_000, endMs: 1_440_000, source: "chapters", endsAtMediaEnd: true, hasContentAfter: false };
const BASE = {
  version: 1, itemId: "item-1", runtimeMs: 1_440_000, segments: [SEGMENT, OUTRO],
  libraryId: "lib-1", resolvedAt: "2026-08-28T00:00:00.000Z",
};

const FIELD_VARIANTS: Record<string, unknown[]> = {
  version: [1, 2, 0, 1.5, "1", true, null, undefined],
  itemId: ["", "abc", 5, null, undefined, {}],
  segments: [[], null, undefined, {}, "x", [null, 5, "seg", [], {}, [SEGMENT]]],
  runtimeMs: [0, -5, 1_234.5, 1_234.4, 0.4, 0.5, 2.5, "100", null, undefined, true, 1e15],
  libraryId: ["lib", "", null, undefined, 5, {}],
  resolvedAt: ["2026", "", 5, null, undefined],
  analysisPending: [true, false, "true", 1, null, undefined],
};
const SEGMENT_VARIANTS: Record<string, unknown[]> = {
  type: ["Intro", "Outro", "Recap", "Preview", "Commercial", "intro", "Unknown", "", 5, null, undefined],
  startMs: [0, -10, 500.25, 89_999.5, 90_000, 90_001, "1000", null, undefined, true],
  endMs: [1_001, 1_000, 999, 1_000.5, 0, "90000", null, undefined],
  source: ["jellyfin", "chapters", "frames", "audio", "autre", "", null, undefined, 5],
  endsAtMediaEnd: [true, false, "true", 1, null, undefined],
  hasContentAfter: [true, false, "true", 1, 0, null, undefined],
};

const PARSE_INPUTS: ParityInput<{ raw?: unknown }>[] = [];
for (const raw of [null, 5, "texte", true, [], [BASE], {}, BASE, { ...BASE, analysisPending: true, extra: "ignoré" }]) {
  PARSE_INPUTS.push({ name: `forme ${label(raw).slice(0, 60)}`, input: json({ raw }) });
}
for (const [field, values] of Object.entries(FIELD_VARIANTS)) {
  for (const value of values) {
    PARSE_INPUTS.push({ name: `${field} = ${label(value)}`, input: json({ raw: { ...BASE, [field]: value } }) });
  }
}
for (const [field, values] of Object.entries(SEGMENT_VARIANTS)) {
  for (const value of values) {
    PARSE_INPUTS.push({
      name: `segment.${field} = ${label(value)}`,
      input: json({ raw: { ...BASE, segments: [{ ...SEGMENT, [field]: value }, OUTRO] } }),
    });
  }
}

interface HelpersInput {
  runtimeMs: number | string;
  value?: unknown;
  segments: ResolvedSegment[];
  kind: SegmentType;
  itemId: string;
  resolvedAt: string;
  emptyRuntimeMs?: number;
  libraryId?: string | null;
}

const seg = (type: SegmentType, startMs: number, endMs: number, extra: Partial<ResolvedSegment> = {}): ResolvedSegment => ({
  type, startMs, endMs, source: "jellyfin", endsAtMediaEnd: false, hasContentAfter: false, ...extra,
});
const RUNTIMES: Array<number | string> = [
  0, -1, 1, 1_000, 4_499_999, 4_500_000, 4_500_001, 1_343_000, 1_302_000, 7_560_000, 0.5, "NaN", "Infinity", "-Infinity",
];
const VALUES: unknown[] = [
  "Intro", "Outro", "Recap", "Preview", "Commercial", "intro", "INTRO", " Intro", "", 0, 1, null, true, [], {}, ["Intro"], undefined,
];
const LISTS: ResolvedSegment[][] = [
  [],
  [seg("Intro", 0, 90_000)],
  [seg("Recap", 0, 30_000), seg("Intro", 30_000, 120_000), seg("Outro", 1_300_000, 1_380_000, { hasContentAfter: true })],
  [seg("Outro", 1_200_000, 1_290_000, { hasContentAfter: true }), seg("Outro", 1_320_000, 1_440_000, { endsAtMediaEnd: true, source: "frames" })],
  [seg("Commercial", 600_000, 630_000), seg("Preview", 1_400_000, 1_420_000), seg("Intro", 10, 20), seg("Intro", 40, 50, { source: "audio" })],
];
const KINDS: SegmentType[] = ["Intro", "Outro", "Recap", "Preview", "Commercial"];
const EMPTY_RUNTIMES: Array<number | undefined> = [undefined, 0, 1_440_000, 1_234.5];
const LIBRARIES: Array<string | null | undefined> = [undefined, null, "lib-1", ""];

const HELPER_INPUTS: ParityInput<HelpersInput>[] = [];
for (let index = 0; index < 85; index++) {
  const input: HelpersInput = {
    runtimeMs: RUNTIMES[index % RUNTIMES.length], value: VALUES[index % VALUES.length],
    segments: LISTS[index % LISTS.length], kind: KINDS[index % KINDS.length],
    itemId: `item-${index % 3}`, resolvedAt: index % 2 === 0 ? "2026-08-28T00:00:00.000Z" : "",
    emptyRuntimeMs: EMPTY_RUNTIMES[index % EMPTY_RUNTIMES.length], libraryId: LIBRARIES[index % LIBRARIES.length],
  };
  HELPER_INPUTS.push({
    name: `durée ${input.runtimeMs}, valeur ${label(input.value)}, liste ${index % LISTS.length}, ${input.kind}`,
    input: json(input),
  });
}

describe("contrat des segments — parité", () => {
  parityCases("playback/segments.parseResponse.cases.json", PARSE_INPUTS, (input) =>
    parsePlaybackSegmentsResponse(input.raw));

  parityCases("playback/segments.typeHelpers.cases.json", HELPER_INPUTS, (input) => ({
    minCredibleOutroMs: flat(minCredibleOutroMs(Number(input.runtimeMs))),
    isSegmentType: isSegmentType(input.value),
    findSegment: findSegment(input.segments, input.kind),
    findSegments: findSegments(input.segments, input.kind),
    empty: emptyPlaybackSegments(input.itemId, input.resolvedAt, input.emptyRuntimeMs, input.libraryId ?? undefined),
  }));
});
