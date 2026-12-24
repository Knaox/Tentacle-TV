/**
 * Parité du candidat de saut avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/skip_candidate.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ResolvedSegment, SegmentType } from "./segmentTypes";
import { DEFAULT_PLAYBACK_SETTINGS, type PlaybackSettings, type SegmentAction, type SegmentSettings } from "./playbackSettings";
import { findSkipCandidate, segmentSettingsFor, type SkipCandidateInput } from "./skipCandidate";

interface Input extends SkipCandidateInput {
  /** Le type dont on demande le réglage (`segmentSettingsFor`). */
  kind: SegmentType;
}

const seg = (type: SegmentType, startMs: number, endMs: number, extra: Partial<ResolvedSegment> = {}): ResolvedSegment => ({
  type, startMs, endMs, source: "jellyfin", endsAtMediaEnd: false, hasContentAfter: false, ...extra,
});
const rule = (action: SegmentAction, countdownVisible = true, autoDelayMs = 5_000): SegmentSettings => ({ action, countdownVisible, autoDelayMs });
const all = (settings: SegmentSettings): PlaybackSettings => ({
  ...DEFAULT_PLAYBACK_SETTINGS, intro: settings, outro: settings, outroFilm: settings, recap: settings, preview: settings,
});

const SETTINGS: Array<[string, PlaybackSettings]> = [
  ["défauts", DEFAULT_PLAYBACK_SETTINGS],
  ["tout éteint", all(rule("off"))],
  ["tout en bouton", all(rule("button", false, 0))],
  ["tout automatique, décompte caché", all(rule("auto", false, 3_000))],
  ["mixte", {
    ...DEFAULT_PLAYBACK_SETTINGS, intro: rule("button"), outro: rule("auto", true, 8_000),
    outroFilm: rule("button", false, 0), recap: rule("auto", false, 1_500), preview: rule("off"),
  }],
];

/** Chaque liste, et les positions qui la sondent (dans chaque passage, au bord de sa fenêtre, ailleurs). */
const LISTS: Array<[string, ResolvedSegment[], number[]]> = [
  ["aucun segment", [], [0, 700_000]],
  ["épisode complet", [
    seg("Recap", 0, 30_000), seg("Intro", 30_000, 120_000), seg("Commercial", 600_000, 630_000),
    seg("Outro", 1_300_000, 1_380_000, { hasContentAfter: true }), seg("Preview", 1_400_000, 1_420_000),
  ], [2_000, 5_000, 15_000, 29_000, 32_000, 119_000, 610_000, 700_000, 1_302_000, 1_379_000, 1_390_000, 1_402_000, 1_410_000, 1_415_000]],
  ["générique jusqu'au bout", [seg("Intro", 0, 90_000), seg("Outro", 1_300_000, 1_440_000, { endsAtMediaEnd: true })], [0, 1_299_999, 1_300_000, 1_438_999, 1_439_000]],
  ["deux génériques", [
    seg("Outro", 1_200_000, 1_290_000, { hasContentAfter: true }),
    seg("Outro", 1_320_000, 1_440_000, { endsAtMediaEnd: true, source: "frames" }),
  ], [1_210_000, 1_300_000, 1_330_000]],
  ["deux génériques, le premier sans scène déclarée", [seg("Outro", 1_200_000, 1_290_000), seg("Outro", 1_320_000, 1_440_000)], [1_210_000, 1_330_000]],
  ["deux génériques qui se chevauchent", [seg("Outro", 1_200_000, 1_330_000), seg("Outro", 1_320_000, 1_440_000)], [1_210_000, 1_325_000, 1_335_000]],
  ["générique final collé au premier", [seg("Outro", 1_200_000, 1_320_000), seg("Outro", 1_320_000, 1_440_000)], [1_319_500, 1_321_000]],
  ["aperçu seul", [seg("Preview", 1_400_000, 1_430_000, { hasContentAfter: true })], [1_405_000]],
  ["le générique final d'abord dans la liste", [seg("Outro", 1_320_000, 1_440_000), seg("Outro", 1_200_000, 1_290_000, { hasContentAfter: true })], [1_330_000]],
];
const KINDS: SegmentType[] = ["Intro", "Outro", "Recap", "Preview", "Commercial"];
const FLAGS: Array<[boolean, boolean]> = [[true, true], [true, false], [false, true], [false, false]];
const HOLDS: Array<boolean | undefined> = [undefined, false, undefined, undefined, undefined, undefined, true, undefined, undefined, undefined, undefined];

const INPUTS: ParityInput<Input>[] = [];
// Chaque position de chaque liste, épisode ou film, avec ou sans suite ; réglages et retenue à tour de rôle.
for (const [listName, segments, positions] of LISTS) {
  for (const positionMs of positions) {
    for (const [isEpisode, hasNextEpisode] of FLAGS) {
      const turn = INPUTS.length;
      // Trois réglages par position (les quatre tours d'une position ne retombent jamais sur le même).
      const [settingsName, settings] = SETTINGS[(turn + Math.floor(turn / 4)) % SETTINGS.length];
      const groupHold = HOLDS[turn % HOLDS.length];
      INPUTS.push({
        name: `${listName} — ${positionMs} ms, ${isEpisode ? "épisode" : "film"}, suite ${hasNextEpisode}, ${settingsName}, retenue ${groupHold}`,
        input: { segments, positionMs, hasStarted: turn % 11 !== 10, isEpisode, hasNextEpisode, settings, groupHold, kind: KINDS[turn % KINDS.length] },
      });
    }
  }
}
// Chaque réglage sur les positions qui tranchent : intro, générique à scène, générique sans scène, générique final.
const KEY: Array<[string, ResolvedSegment[], number]> = [
  ["intro", LISTS[1][1], 32_000], ["générique à scène", LISTS[1][1], 1_302_000],
  ["générique sans scène", LISTS[2][1], 1_310_000], ["générique final", LISTS[3][1], 1_330_000],
];
for (const [settingsName, settings] of SETTINGS) {
  for (const [keyName, segments, positionMs] of KEY) {
    // L'intro ne dépend ni du genre ni de la suite : un seul tour.
    for (const [isEpisode, hasNextEpisode] of keyName === "intro" ? FLAGS.slice(0, 1) : FLAGS) {
      const turn = INPUTS.length;
      INPUTS.push({
        name: `${settingsName} — ${keyName}, ${isEpisode ? "épisode" : "film"}, suite ${hasNextEpisode}`,
        input: { segments, positionMs, hasStarted: true, isEpisode, hasNextEpisode, settings, kind: KINDS[turn % KINDS.length] },
      });
    }
  }
}

describe("candidat de saut — parité", () => {
  parityCases("playback/segments.skipCandidate.cases.json", INPUTS, (input) => ({
    candidate: findSkipCandidate(input),
    settingsFor: segmentSettingsFor(input.settings, input.kind, input.isEpisode),
  }));
});
