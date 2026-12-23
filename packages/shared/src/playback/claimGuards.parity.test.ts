/**
 * Parité de la garde de vraisemblance avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/claim_guards.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { SegmentType } from "./segmentTypes";
import type { BoundsByType, RawBounds } from "./segmentChapters";
import { applyClaimGuards } from "./claimGuards";

/** Ce que voit la règle est ce que lit Rust : l'entrée passe par JSON (et la règle travaille sur une copie). */
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;
type Entries = Array<[SegmentType, RawBounds[]]>;

const RUNTIME = 1_410_000; // Re:Zero S4E4, 23 min 30
const bound = (startMs: number, endMs: number, source: RawBounds["source"] = "jellyfin"): RawBounds => ({ startMs, endMs, source });
const intro = (startMs: number): RawBounds => bound(startMs, startMs + 48_000);
const OUTRO: [SegmentType, RawBounds[]] = ["Outro", [bound(1_152_000, 1_236_000)]];
const RECAP: [SegmentType, RawBounds[]] = ["Recap", [bound(0, 36_000, "chapters")]];

/** Les débuts d'intro autour de la moitié du média, à la milliseconde. */
const STARTS = [0, 138_000, RUNTIME / 4, RUNTIME / 2 - 1, RUNTIME / 2, RUNTIME / 2 + 0.5, RUNTIME / 2 + 1, 1_152_000, RUNTIME, -10];

const BOUNDS: Array<[string, Entries]> = [
  ["aucune borne", []],
  ["aucune intro", [OUTRO, RECAP]],
  ["liste d'intros vide", [RECAP, ["Intro", []], OUTRO]],
  ["deux intros, la seconde en fin de fichier", [RECAP, ["Intro", [intro(138_000), intro(1_152_000)]], OUTRO]],
  ["deux intros, la première en fin de fichier", [["Intro", [intro(1_152_000), intro(138_000)]], OUTRO]],
  ["deux intros en fin de fichier", [OUTRO, ["Intro", [intro(1_152_000), intro(1_200_000)]], RECAP]],
  ["trois intros, une seule vraie", [["Intro", [intro(900_000), intro(0), intro(1_300_000)]], ["Preview", [bound(1_380_000, 1_400_000)]]]],
];
for (const startMs of STARTS) {
  BOUNDS.push([`intro à ${startMs} ms`, [RECAP, ["Intro", [intro(startMs)]], OUTRO]]);
}

interface Input {
  bounds: Entries;
  runtimeMs: number;
}
const INPUTS: ParityInput<Input>[] = [];
for (const [name, bounds] of BOUNDS) {
  for (const runtimeMs of [RUNTIME, 0, -1, 96_000, 2 * 1_152_000, 2 * 1_152_000 - 1]) {
    INPUTS.push({ name: `${name} · durée ${runtimeMs}`, input: json({ bounds, runtimeMs }) });
  }
}

describe("garde de vraisemblance — parité", () => {
  parityCases("playback/segments.claimGuards.cases.json", INPUTS, (input) => {
    const bounds: BoundsByType = new Map(json(input.bounds));
    applyClaimGuards(bounds, input.runtimeMs);
    return [...bounds.entries()];
  });
});
