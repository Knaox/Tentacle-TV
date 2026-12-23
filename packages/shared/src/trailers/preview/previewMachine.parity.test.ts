/**
 * Parité de la MACHINE de l'aperçu avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/preview/`) — des suites
 * d'évènements tirées d'un hasard FIXE (rejouables), chacune avec l'état et ses
 * lectures après chaque évènement : `core/parity/discovery/previewReduce.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  INITIAL_TRAILER_PREVIEW_STATE, nextTrailerPreviewDeadline, reduceTrailerPreview, trailerPreviewMounted,
  trailerPreviewPlaying, trailerPreviewVideoReady, trailerPreviewVisible, trailerPreviewWantsStream,
  type TrailerPreviewEvent, type TrailerPreviewState,
} from "./previewMachine";
import { TRAILER_PREVIEW_TIMING, type TrailerPreviewTiming } from "./previewTiming";

const KINDS = [
  "hover", "unhover", "move", "block", "unblock", "tick", "streamFound", "streamMissing", "streamRetry",
  "videoReady", "stillReady", "videoFragment", "videoFailed", "videoEnded", "preempted", "restart",
] as const;

/** Un hasard rejouable (mulberry32). */
function random(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Une suite plausible : le survol d'abord, des pas de 0 à 1,5 s, les évènements du flux mêlés. */
function sequence(seed: number, length: number): TrailerPreviewEvent[] {
  const next = random(seed);
  let at = 1_000;
  const events: TrailerPreviewEvent[] = [{ type: "hover", at }];
  for (let index = 1; index < length; index += 1) {
    at += Math.floor(next() * 1_500);
    const type = KINDS[Math.floor(next() * KINDS.length)];
    events.push(type === "streamRetry" ? { type, at, retryAt: at + Math.floor(next() * 4_000) } : { type, at });
  }
  return events;
}

/** Les temps d'un téléviseur : une autre forme sur la même machine. */
const TV_TIMING: TrailerPreviewTiming = { ...TRAILER_PREVIEW_TIMING, intentMs: 450, intentStillMs: 0, revealMs: 800, maxRetries: 1 };

interface Step {
  state: TrailerPreviewState;
  deadline: number | null;
  mounted: boolean;
  visible: boolean;
  videoReady: boolean;
  playing: boolean;
  wantsStream: boolean;
}

function run({ events, timing }: { events: TrailerPreviewEvent[]; timing?: TrailerPreviewTiming }): Step[] {
  const used = timing ?? TRAILER_PREVIEW_TIMING;
  let state = INITIAL_TRAILER_PREVIEW_STATE;
  return events.map((event) => {
    state = reduceTrailerPreview(state, event, used);
    return {
      state,
      deadline: nextTrailerPreviewDeadline(state, used),
      mounted: trailerPreviewMounted(state),
      visible: trailerPreviewVisible(state),
      videoReady: trailerPreviewVideoReady(state),
      playing: trailerPreviewPlaying(state),
      wantsStream: trailerPreviewWantsStream(state),
    };
  });
}

/** Le parcours heureux, à la main : survol, intention, flux, image du titre, fragment, vidéo, départ. */
const HAPPY: TrailerPreviewEvent[] = [
  { type: "hover", at: 0 }, { type: "tick", at: 200 }, { type: "streamFound", at: 260 }, { type: "stillReady", at: 300 },
  { type: "videoFragment", at: 400 }, { type: "tick", at: 600 }, { type: "videoReady", at: 700 },
  { type: "unhover", at: 2_000 }, { type: "hover", at: 2_100 }, { type: "videoEnded", at: 9_000 }, { type: "tick", at: 9_300 },
];

const cases: ParityInput<{ events: TrailerPreviewEvent[]; timing?: TrailerPreviewTiming }>[] = [
  { name: "parcours heureux", input: { events: HAPPY } },
  { name: "parcours heureux, téléviseur", input: { events: HAPPY, timing: TV_TIMING } },
  ...Array.from({ length: 36 }, (_, index) => ({
    name: `suite tirée ${index + 1}`,
    input: { events: sequence(index + 1, 14), timing: index % 3 === 2 ? TV_TIMING : undefined },
  })),
];

describe("machine de l'aperçu — parité", () => {
  parityCases("discovery/previewReduce.cases.json", cases, run);
});
