/**
 * Parité des règles de sourdine avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/skip_muting.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { SegmentType } from "./segmentTypes";
import { hasRewoundPastSkip, isSegmentSilenced, segmentsRewoundInto, segmentsToRelease } from "./skipMuting";

interface Input {
  muted: SegmentType[];
  kind: SegmentType;
  controlsVisible?: boolean;
  /** Un nombre, ou "NaN" / "Infinity" / "-Infinity" (JSON ne les porte pas). */
  positionMs: number | string;
  targetMs: number | string | null;
  refusedAt: Array<[SegmentType, number]>;
  groupSession: boolean;
}

const KINDS: SegmentType[] = ["Intro", "Outro", "Recap", "Preview", "Commercial"];
const MUTED: SegmentType[][] = [[], ["Intro"], ["Outro", "Recap"], ["Preview", "Intro", "Outro", "Recap", "Commercial"], ["Commercial"]];
const CONTROLS: Array<boolean | undefined> = [undefined, true, false];
/** Autour de la tolérance d'une seconde, de part et d'autre. */
const POSITIONS: Array<number | string> = [0, 28_999, 28_999.5, 29_000, 29_001, 30_000, 31_000, 89_000, 1_300_000, -5, "NaN", "Infinity", "-Infinity"];
const TARGETS: Array<number | string | null> = [null, 30_000, 0, 999, 1_000, 1_001, 90_000, "NaN", "Infinity"];
const REFUSED: Array<Array<[SegmentType, number]>> = [
  [],
  [["Intro", 30_000]],
  [["Outro", 1_310_000], ["Intro", 30_000], ["Recap", 5_000]],
  [["Recap", 29_999], ["Preview", 30_000], ["Commercial", 30_001]],
  [["Intro", 0], ["Outro", 1_000]],
];

const INPUTS: ParityInput<Input>[] = [];
// Chaque position face à chaque cible ; le reste tourne.
POSITIONS.forEach((positionMs, positionIndex) => {
  TARGETS.forEach((targetMs, targetIndex) => {
    const turn = positionIndex * TARGETS.length + targetIndex;
    INPUTS.push({
      name: `position ${positionMs}, cible ${targetMs}, tour ${turn}`,
      input: {
        muted: MUTED[turn % MUTED.length], kind: KINDS[turn % KINDS.length], controlsVisible: CONTROLS[turn % CONTROLS.length],
        positionMs, targetMs, refusedAt: REFUSED[turn % REFUSED.length], groupSession: turn % 4 === 3,
      },
    });
  });
});
// Chaque sourdine face à chaque type et chaque état de l'habillage.
for (const muted of MUTED) {
  for (const kind of KINDS) {
    for (const controlsVisible of CONTROLS) {
      INPUTS.push({
        name: `sourdine [${muted.join(",")}], ${kind}, habillage ${controlsVisible}`,
        input: { muted, kind, controlsVisible, positionMs: 0, targetMs: null, refusedAt: [], groupSession: false },
      });
    }
  }
}

const decode = (value: number | string): number => Number(value);

describe("sourdines — parité", () => {
  parityCases("playback/segments.skipMuting.cases.json", INPUTS, (input) => {
    const refusedAt = new Map(input.refusedAt);
    const positionMs = decode(input.positionMs);
    return {
      silenced: isSegmentSilenced(new Set(input.muted), input.kind, input.controlsVisible),
      // Une table (type → position) répond aussi à la forme d'une sourdine.
      silencedByMap: isSegmentSilenced(refusedAt, input.kind, input.controlsVisible),
      rewound: hasRewoundPastSkip(positionMs, input.targetMs === null ? null : decode(input.targetMs)),
      rewoundInto: segmentsRewoundInto(refusedAt, positionMs),
      toRelease: segmentsToRelease(refusedAt, positionMs, input.groupSession),
    };
  });
});
