/**
 * Parité de l'arbitre d'overlay avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/overlay_arbiter.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ResolvedSegment, SegmentType } from "./segmentTypes";
import { DEFAULT_PLAYBACK_SETTINGS, type PlaybackSettings, type SegmentAction, type SegmentSettings } from "./playbackSettings";
import { arbitrateOverlay, type ArbiterInput, type OverlayDismissals } from "./overlayArbiter";

/** L'entrée telle qu'elle tient en JSON : les sourdines sont une liste de types. */
type Input = Omit<ArbiterInput, "mutedSegments"> & { mutedSegments?: SegmentType[] };

const R = 1_440_000;
const seg = (type: SegmentType, startMs: number, endMs: number, extra: Partial<ResolvedSegment> = {}): ResolvedSegment => ({
  type, startMs, endMs, source: "jellyfin", endsAtMediaEnd: false, hasContentAfter: false, ...extra,
});
const rule = (action: SegmentAction, countdownVisible = true, autoDelayMs = 5_000): SegmentSettings => ({ action, countdownVisible, autoDelayMs });
const all = (settings: SegmentSettings): Partial<PlaybackSettings> => ({ intro: settings, outro: settings, outroFilm: settings, recap: settings, preview: settings });
const D = DEFAULT_PLAYBACK_SETTINGS;

const SETTINGS: Array<[string, PlaybackSettings]> = [
  ["défauts", D],
  ["sauts éteints", { ...D, ...all(rule("off")) }],
  ["sauts automatiques, décompte caché", { ...D, ...all(rule("auto", false, 3_000)) }],
  ["sauts automatiques, décompte visible", { ...D, ...all(rule("auto")) }],
  ["fiche éteinte", { ...D, next: { ...D.next, nextCard: false } }],
  ["décompte et affiche de fin éteints", { ...D, next: { ...D.next, nextCountdown: false, nextFinalCard: false } }],
  ["avant la fin, 45 s", { ...D, next: { ...D.next, nextTrigger: "beforeEnd", beforeEndDefault: { mode: "seconds", value: 45 } } }],
];
const DISMISSALS: Array<[string, OverlayDismissals]> = [
  ["aucun refus", { segments: {}, nextCard: false, finalCard: false }],
  ["générique refusé", { segments: { Outro: true }, nextCard: false, finalCard: false }],
  ["intro, récap et aperçu refusés", { segments: { Intro: true, Recap: true, Preview: true, Outro: false }, nextCard: false, finalCard: false }],
  ["fiche refusée", { segments: {}, nextCard: true, finalCard: false }],
  ["affiche de fin refusée", { segments: {}, nextCard: false, finalCard: true }],
  ["fiche et générique refusés", { segments: { Outro: true }, nextCard: true, finalCard: true }],
];
const MUTED: Array<SegmentType[] | undefined> = [undefined, ["Outro"], [], ["Intro", "Recap", "Preview"], undefined];
const CONTROLS: Array<boolean | undefined> = [undefined, true, false];
const COUNTDOWNS: Array<ArbiterInput["countdowns"]> = [{ skip: null, next: null }, { skip: 3, next: 8 }, { skip: 5, next: null }, { skip: null, next: 10 }];
const FLAGS: Array<[boolean, boolean]> = [[true, true], [true, false], [false, true], [false, false]];

/** Chaque liste, et les positions qui la sondent. */
const LISTS: Array<[string, ResolvedSegment[], number[]]> = [
  ["épisode complet", [
    seg("Recap", 0, 30_000), seg("Intro", 30_000, 120_000), seg("Commercial", 600_000, 630_000),
    seg("Outro", 1_300_000, 1_380_000, { hasContentAfter: true }), seg("Preview", 1_400_000, 1_420_000),
  ], [5_000, 40_000, 610_000, 700_000, 1_310_000, 1_379_500, 1_390_000, 1_405_000]],
  ["générique jusqu'au bout", [seg("Intro", 0, 90_000), seg("Outro", 1_300_000, R, { endsAtMediaEnd: true, source: "chapters" })], [1_200_000, 1_310_000]],
  ["deux génériques", [
    seg("Outro", 1_200_000, 1_290_000, { hasContentAfter: true }), seg("Outro", 1_320_000, R, { endsAtMediaEnd: true }),
  ], [1_210_000, 1_300_000, 1_330_000]],
  ["aucun générique", [seg("Intro", 0, 90_000)], [1_390_000, 1_400_000, 1_415_000]],
];

const INPUTS: ParityInput<Input>[] = [];
// Chaque position de chaque liste, épisode ou film, avec ou sans suite, deux ou trois tours : tout le reste
// tourne, sur des périodes premières entre elles pour que les combinaisons se croisent.
for (const [listName, segments, positions] of LISTS) {
  for (const [positionIndex, positionMs] of positions.entries()) {
    for (const [isEpisode, hasNextEpisode] of FLAGS) {
      for (let lap = 0; lap < (positionIndex % 2 === 0 ? 3 : 2); lap++) {
        const turn = INPUTS.length;
        const [settingsName, settings] = SETTINGS[turn % SETTINGS.length];
        const [dismissedName, dismissed] = DISMISSALS[(turn + lap) % DISMISSALS.length];
        const mutedSegments = MUTED[turn % MUTED.length];
        const controlsVisible = CONTROLS[(turn + Math.floor(turn / 5)) % CONTROLS.length];
        const playbackEnded = turn % 8 === 7;
        INPUTS.push({
          name: `${listName} — ${positionMs} ms, ${isEpisode ? "épisode" : "film"}, suite ${hasNextEpisode}, ${settingsName}, ${dismissedName}, ` +
            `sourdines ${mutedSegments?.join("+") ?? "absentes"}, habillage ${controlsVisible}${playbackEnded ? ", fin de lecture" : ""}`,
          input: {
            positionMs, runtimeMs: turn % 19 === 18 ? 0 : R, hasStarted: turn % 13 !== 12, playbackEnded, segments, isEpisode, hasNextEpisode,
            settings, libraryId: [undefined, null, "séries"][turn % 3], controlsVisible,
            postCreditsClaimed: turn % 9 === 8 ? true : turn % 9 === 4 ? false : undefined, mutedSegments, dismissed,
            countdowns: COUNTDOWNS[turn % COUNTDOWNS.length], groupHold: turn % 11 === 10 ? true : turn % 11 === 5 ? false : undefined,
          },
        });
      }
    }
  }
}

// Les cas nommés de la refonte, un par règle.
const base: Input = {
  positionMs: 0, runtimeMs: R, hasStarted: true, playbackEnded: false, segments: [], isEpisode: true, hasNextEpisode: true,
  settings: D, dismissed: DISMISSALS[0][1], countdowns: { skip: 4, next: 9 },
};
const toTheEnd = LISTS[1][1];
const withScene = [seg("Outro", 1_300_000, 1_380_000, { hasContentAfter: true })];
const named = (name: string, patch: Partial<Input>): void => { INPUTS.push({ name, input: { ...base, ...patch } }); };
named("générique jusqu'au bout : la carte, aucun bouton", { segments: toTheEnd, positionMs: 1_310_000 });
named("générique à scène : aller à la scène", { segments: withScene, positionMs: 1_310_000 });
named("ni segment ni chapitre : la carte au repli temporel", { positionMs: 1_415_000 });
named("film au générique sans scène : rien", { segments: toTheEnd, positionMs: 1_310_000, isEpisode: false, hasNextEpisode: false });
named("dernier épisode : « terminer »", { segments: toTheEnd, positionMs: 1_310_000, hasNextEpisode: false });
named("intro en automatique : le décompte du réducteur", { segments: toTheEnd, positionMs: 5_000 });
named("intro en sourdine : plus de croix", { segments: toTheEnd, positionMs: 5_000, mutedSegments: ["Intro"], controlsVisible: true });
named("générique refusé : la pilule rend la main", { segments: withScene, positionMs: 1_310_000, dismissed: DISMISSALS[1][1] });
named("générique refusé et en sourdine : silence sur l'image nue", { segments: withScene, positionMs: 1_310_000, dismissed: DISMISSALS[1][1], mutedSegments: ["Outro"] });
named("générique refusé et en sourdine : la pilule dans l'habillage", { segments: withScene, positionMs: 1_310_000, dismissed: DISMISSALS[1][1], mutedSegments: ["Outro"], controlsVisible: true });
named("pendant la scène post-générique : la pilule", { segments: withScene, positionMs: 1_390_000 });
named("pilule refusée : plus rien sur l'image nue", { segments: withScene, positionMs: 1_390_000, dismissed: DISMISSALS[3][1] });
named("pilule refusée : atteignable dans l'habillage, sans croix", { segments: withScene, positionMs: 1_390_000, dismissed: DISMISSALS[3][1], controlsVisible: true });
named("scène revendiquée : la fiche se tait, pas l'accès", { segments: toTheEnd, positionMs: 1_310_000, postCreditsClaimed: true });
named("fin de lecture : l'affiche, malgré la fiche refusée", { segments: toTheEnd, positionMs: R, playbackEnded: true, dismissed: DISMISSALS[3][1] });
named("fin de lecture : affiche refusée, rien", { segments: toTheEnd, positionMs: R, playbackEnded: true, dismissed: DISMISSALS[4][1] });
named("fin de lecture sans suite : rien", { segments: toTheEnd, positionMs: R, playbackEnded: true, hasNextEpisode: false });
named("rien avant la première image", { segments: toTheEnd, positionMs: 1_310_000, hasStarted: false });
named("Watch Together : rien avant « tous prêts » (intro)", { segments: toTheEnd, positionMs: 5_000, groupHold: true });
named("Watch Together : rien avant « tous prêts » (générique)", { segments: toTheEnd, positionMs: 1_310_000, groupHold: true });
named("Watch Together : tous prêts, le bouton revient", { segments: toTheEnd, positionMs: 5_000, groupHold: false });
const noCountdown: PlaybackSettings = { ...D, next: { ...D.next, nextCountdown: false } };
named("fin de lecture, décompte éteint : l'affiche sans échéance", { segments: toTheEnd, positionMs: R, playbackEnded: true, settings: noCountdown });
named("carte, décompte éteint : la fiche sans échéance", { segments: toTheEnd, positionMs: 1_310_000, settings: noCountdown });
named("fiche éteinte : la pilule prend le relais", { segments: toTheEnd, positionMs: 1_310_000, settings: SETTINGS[4][1] });
named("fiche refusée au générique : la pilule dans l'habillage, sans croix", { segments: toTheEnd, positionMs: 1_310_000, dismissed: DISMISSALS[3][1], controlsVisible: true });
named("fiche refusée au générique : rien sur l'image nue", { segments: toTheEnd, positionMs: 1_310_000, dismissed: DISMISSALS[3][1], controlsVisible: false });
named("générique en sourdine, non refusé : le bouton sans croix", { segments: withScene, positionMs: 1_310_000, mutedSegments: ["Outro"] });
named("fiche et générique refusés, en sourdine, habillage : la pilule sans croix", { segments: withScene, positionMs: 1_310_000, dismissed: DISMISSALS[5][1], mutedSegments: ["Outro"], controlsVisible: true });
named("avant la fin, bibliothèque visée par une règle", {
  positionMs: 1_330_000, libraryId: "animés",
  settings: { ...D, next: { ...D.next, beforeEndRules: [{ libraryIds: ["animés"], mode: "seconds", value: 120 }] } },
});

describe("arbitre d'overlay — parité", () => {
  parityCases("playback/segments.overlayArbiter.cases.json", INPUTS, (input) =>
    arbitrateOverlay({ ...input, mutedSegments: input.mutedSegments === undefined ? undefined : new Set(input.mutedSegments) }));
});
