/**
 * Parité des déclencheurs de l'épisode suivant avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/next_triggers.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ResolvedSegment, SegmentType } from "./segmentTypes";
import { DEFAULT_PLAYBACK_SETTINGS, type NextEpisodeSettings, type PlaybackSettings, type SegmentSettings } from "./playbackSettings";
import { autoNextEligible, nextCardTriggerReached, nextEpisodeReachable, type AutoNextEligibilityInput } from "./nextTriggers";

const R = 1_440_000;
const seg = (type: SegmentType, startMs: number, endMs: number, extra: Partial<ResolvedSegment> = {}): ResolvedSegment => ({
  type, startMs, endMs, source: "jellyfin", endsAtMediaEnd: false, hasContentAfter: false, ...extra,
});
const OFF: SegmentSettings = { action: "off", countdownVisible: true, autoDelayMs: 5_000 };
const next = (over: Partial<NextEpisodeSettings>): NextEpisodeSettings => ({ ...DEFAULT_PLAYBACK_SETTINGS.next, ...over });
const withNext = (over: Partial<NextEpisodeSettings>, base: PlaybackSettings = DEFAULT_PLAYBACK_SETTINGS): PlaybackSettings => ({ ...base, next: next(over) });
const SILENT: PlaybackSettings = { ...DEFAULT_PLAYBACK_SETTINGS, intro: OFF, outro: OFF, outroFilm: OFF, recap: OFF, preview: OFF };

const NEXTS: Array<[string, Partial<NextEpisodeSettings>]> = [
  ["défauts", {}],
  ["avant la fin, 98 %", { nextTrigger: "beforeEnd" }],
  ["avant la fin, 45 s", { nextTrigger: "beforeEnd", beforeEndDefault: { mode: "seconds", value: 45 } }],
  ["repli éteint", { beforeEndEnabled: false }],
  ["avant la fin, repli éteint", { nextTrigger: "beforeEnd", beforeEndEnabled: false }],
  ["règle par bibliothèque", { beforeEndDefault: { mode: "percent", value: 90 }, beforeEndRules: [{ libraryIds: ["animés"], mode: "seconds", value: 120 }] }],
];

/** Chaque liste, et les positions qui la sondent (bords du générique, de sa fenêtre, des seuils « avant la fin »). */
const LISTS: Array<[string, ResolvedSegment[], number[]]> = [
  ["aucun générique", [seg("Intro", 0, 90_000)], [0, 1_295_999, 1_296_000, 1_319_999, 1_320_000, 1_394_999, 1_395_000, 1_411_199, 1_411_200, R]],
  ["générique jusqu'au bout", [seg("Outro", 1_300_000, R, { endsAtMediaEnd: true })], [1_299_999, 1_300_000, 1_411_200, R]],
  ["générique à scène", [seg("Outro", 1_300_000, 1_380_000, { hasContentAfter: true })], [1_299_999, 1_300_000, 1_378_999, 1_379_000, 1_380_000, 1_411_200]],
  ["deux génériques", [
    seg("Outro", 1_200_000, 1_290_000, { hasContentAfter: true }), seg("Outro", 1_320_000, R, { endsAtMediaEnd: true }),
  ], [1_199_999, 1_200_000, 1_288_999, 1_289_000, 1_300_000, 1_319_999, 1_320_000, 1_330_000]],
  ["deux génériques, le premier sans scène", [seg("Outro", 1_200_000, 1_290_000), seg("Outro", 1_320_000, R)], [1_250_000, 1_300_000, 1_330_000]],
  ["générique et aperçu", [seg("Outro", 1_300_000, 1_380_000, { hasContentAfter: true }), seg("Preview", 1_385_000, 1_420_000)], [1_383_000, 1_390_000, 1_419_500]],
];
const LIBRARIES: Array<string | null | undefined> = [undefined, null, "animés", "films"];

const INPUTS: ParityInput<AutoNextEligibilityInput>[] = [];
// Chaque position de chaque liste sous chaque réglage de la suite ; le reste tourne.
for (const [listName, segments, positions] of LISTS) {
  for (const positionMs of positions) {
    for (const [nextName, over] of NEXTS) {
      const turn = INPUTS.length;
      const libraryId = LIBRARIES[turn % LIBRARIES.length];
      const runtimeMs = turn % 10 === 9 ? 0 : R;
      INPUTS.push({
        name: `${listName} — ${positionMs} ms, ${nextName}, bibliothèque ${libraryId}, durée ${runtimeMs}`,
        input: {
          segments, positionMs, hasStarted: true, isEpisode: turn % 9 !== 8, hasNextEpisode: turn % 7 !== 6,
          settings: withNext(over, turn % 3 === 2 ? SILENT : DEFAULT_PLAYBACK_SETTINGS), runtimeMs, libraryId,
          postCreditsClaimed: [undefined, false, undefined, true][turn % 13 === 12 ? 3 : turn % 3],
          groupHold: turn % 17 === 16 ? true : undefined,
        },
      });
    }
  }
}
// Les trois portes de l'éligibilité, une à une, sur une position éligible.
const eligibleBase: AutoNextEligibilityInput = {
  segments: LISTS[1][1], positionMs: 1_310_000, hasStarted: true, isEpisode: true, hasNextEpisode: true,
  settings: DEFAULT_PLAYBACK_SETTINGS, runtimeMs: R,
};
INPUTS.push({ name: "éligible : générique jusqu'au bout, épisode à suite", input: eligibleBase });
INPUTS.push({ name: "scène post-générique revendiquée", input: { ...eligibleBase, postCreditsClaimed: true } });
INPUTS.push({ name: "salle pas « tous prêts »", input: { ...eligibleBase, groupHold: true } });
INPUTS.push({ name: "retenue levée", input: { ...eligibleBase, groupHold: false, postCreditsClaimed: false } });
INPUTS.push({ name: "dernier épisode : « terminer » occupe la surface", input: { ...eligibleBase, hasNextEpisode: false } });
INPUTS.push({ name: "film : rien au générique sans scène", input: { ...eligibleBase, isEpisode: false } });
INPUTS.push({ name: "lecture pas démarrée", input: { ...eligibleBase, hasStarted: false } });
INPUTS.push({ name: "bouton vers la scène : ni carte ni minuteur", input: { ...eligibleBase, segments: LISTS[2][1] } });
INPUTS.push({ name: "bouton éteint par réglage : la carte parle", input: { ...eligibleBase, segments: LISTS[2][1], settings: SILENT } });
INPUTS.push({ name: "durée inconnue, avant la fin", input: { ...eligibleBase, segments: [], runtimeMs: 0 } });
INPUTS.push({ name: "durée inconnue, générique connu", input: { ...eligibleBase, runtimeMs: 0 } });

describe("déclencheurs de la suite — parité", () => {
  parityCases("playback/segments.nextTriggers.cases.json", INPUTS, (input) => ({
    triggerReached: nextCardTriggerReached(input.positionMs, input.runtimeMs, input.segments, input.settings.next, input.libraryId ?? undefined),
    reachable: nextEpisodeReachable(input.positionMs, input.runtimeMs, input.segments, input.settings.next, input.libraryId ?? undefined),
    eligible: autoNextEligible(input),
  }));
});
