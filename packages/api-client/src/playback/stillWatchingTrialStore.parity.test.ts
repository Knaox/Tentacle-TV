/**
 * Parité du magasin de l'essai de « Vous regardez encore ? » avec le cœur
 * Rust (`core/crates/tentacle-core/src/playback/still_watching/trial_store.rs`) :
 * des SUITES de gestes (armer, renoncer, laisser passer le temps, lire), le
 * magasin et le minuteur après chacun — cas communs `core/parity/playback/`.
 */
import { describe, vi } from "vitest";
import {
  DEFAULT_STILL_WATCHING_SETTINGS, initialStillWatchingSession, STILL_WATCHING_TRIAL_TTL_MS,
  type StillWatchingSession, type StillWatchingSettings,
} from "@tentacle-tv/shared";
import {
  armStillWatchingTrialNow, cancelStillWatchingTrial, consumeStillWatchingTrial, readStillWatchingTrial,
  resetStillWatchingTrial, stillWatchingTrialSource, tickWithStillWatchingTrial,
} from "./stillWatchingTrialStore";

import { parityCases } from "@tentacle-tv/core/parity";

type Event =
  | { t: "advance"; ms: number }
  | { t: "arm" }
  | { t: "cancel" }
  | { t: "consume" }
  | { t: "reset" }
  /** Un battement, à l'heure qu'il est. */
  | { t: "tick"; playing: boolean }
  /** `seconds` battements, une seconde l'un après l'autre (comme `useStillWatching`). */
  | { t: "play"; seconds: number; playing: boolean };
interface Input {
  settings: StillWatchingSettings;
  events: Event[];
}

/** L'heure de départ du banc — la même côté Rust. */
const T0 = 1_792_094_400_000;

/** Le magasin est un singleton à minuterie : horloge simulée, remis à zéro avant et après. */
function play(input: Input) {
  vi.useFakeTimers();
  vi.setSystemTime(T0);
  resetStillWatchingTrial();
  let notified = 0;
  const unsubscribe = stillWatchingTrialSource.subscribe(() => { notified += 1; });
  let session: StillWatchingSession = initialStillWatchingSession();
  const tick = (playing: boolean) => {
    session = tickWithStillWatchingTrial(session, { now: Date.now(), playing, settings: input.settings });
  };
  try {
    return input.events.map((event) => {
      notified = 0;
      if (event.t === "advance") vi.advanceTimersByTime(event.ms);
      else if (event.t === "arm") armStillWatchingTrialNow();
      else if (event.t === "cancel") cancelStillWatchingTrial();
      else if (event.t === "consume") consumeStillWatchingTrial();
      else if (event.t === "reset") resetStillWatchingTrial();
      else if (event.t === "tick") tick(event.playing);
      else {
        for (let i = 0; i < event.seconds; i += 1) {
          vi.advanceTimersByTime(1_000);
          tick(event.playing);
        }
      }
      return { armed: stillWatchingTrialSource.readArmed(), trial: readStillWatchingTrial(), notified, session };
    });
  } finally {
    unsubscribe();
    resetStillWatchingTrial();
    vi.useRealTimers();
  }
}

const SETTINGS: StillWatchingSettings = { ...DEFAULT_STILL_WATCHING_SETTINGS, countdownMs: 10_000 };
const OFF: StillWatchingSettings = { ...SETTINGS, enabled: false };
const arm: Event = { t: "arm" };
const advance = (ms: number): Event => ({ t: "advance", ms });
const watch = (seconds: number, playing = true): Event => ({ t: "play", seconds, playing });

/** Les cas de `stillWatchingTrialStore.test.ts`. */
const SCRIPTED: Array<{ name: string; input: Input }> = [
  { name: "armé, il attend la lecture", input: { settings: SETTINGS, events: [arm] } },
  { name: "oublié, il s'éteint seul et le dit", input: { settings: SETTINGS, events: [arm, advance(STILL_WATCHING_TRIAL_TTL_MS - 1), advance(1)] } },
  { name: "réarmé, il repart de zéro", input: { settings: SETTINGS, events: [arm, advance(STILL_WATCHING_TRIAL_TTL_MS - 1_000), arm, advance(5_000), advance(STILL_WATCHING_TRIAL_TTL_MS)] } },
  { name: "annulé, plus rien", input: { settings: SETTINGS, events: [arm, { t: "cancel" }, { t: "cancel" }, advance(STILL_WATCHING_TRIAL_TTL_MS)] } },
  { name: "la question après vingt secondes, puis l'essai consommé", input: { settings: SETTINGS, events: [arm, watch(20), watch(1)] } },
  { name: "le décompte et la pause sont ceux du réglage", input: { settings: SETTINGS, events: [arm, watch(21), watch(9), watch(1), watch(4)] } },
  { name: "une lecture en pause ne compte pas : l'essai attend", input: { settings: SETTINGS, events: [arm, watch(60, false), watch(25)] } },
  { name: "sans essai, rien ne change", input: { settings: SETTINGS, events: [watch(120), { t: "consume" }, { t: "reset" }] } },
  { name: "un réglage coupé ne pose aucune question, l'essai reste en attente", input: { settings: OFF, events: [arm, watch(30)] } },
  { name: "consommé à la main, la minuterie tombe", input: { settings: SETTINGS, events: [arm, { t: "consume" }, { t: "consume" }, advance(STILL_WATCHING_TRIAL_TTL_MS)] } },
  { name: "un réglage déjà plus court que l'essai garde le sien", input: { settings: { enabled: true, afterMs: 15_000, countdownMs: 5_000 }, events: [arm, watch(15), watch(1), watch(5)] } },
  { name: "éteint pendant la lecture : la question attend le réglage du compte", input: { settings: { enabled: true, afterMs: 30_000, countdownMs: 5_000 }, events: [arm, watch(10), advance(STILL_WATCHING_TRIAL_TTL_MS), watch(15), watch(10)] } },
];

/** Un hasard REJOUABLE (mulberry32) : les mêmes suites à chaque passage. */
function seeded(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const random = seeded(20261112);
const pick = <V,>(list: readonly V[]): V => list[Math.floor(random() * list.length)];
const WAITS = [1, 1_000, 5_000, 20_000, 60_000, STILL_WATCHING_TRIAL_TTL_MS - 21_000, STILL_WATCHING_TRIAL_TTL_MS - 1, STILL_WATCHING_TRIAL_TTL_MS];
const ALL_SETTINGS: StillWatchingSettings[] = [SETTINGS, SETTINGS, OFF, { enabled: true, afterMs: 15_000, countdownMs: 5_000 }, { enabled: true, afterMs: 25_000, countdownMs: 5_000 }];

const RANDOM: Array<{ name: string; input: Input }> = [];
for (let i = 0; i < 70; i++) {
  const events: Event[] = [];
  const count = 4 + Math.floor(random() * 7);
  for (let j = 0; j < count; j++) {
    const roll = random();
    if (roll < 0.25) events.push(arm);
    else if (roll < 0.55) events.push(watch(pick([1, 5, 10, 19, 20, 21, 30]), random() < 0.85));
    else if (roll < 0.75) events.push(advance(pick(WAITS)));
    else if (roll < 0.83) events.push({ t: "tick", playing: random() < 0.8 });
    else if (roll < 0.9) events.push({ t: "cancel" });
    else if (roll < 0.96) events.push({ t: "consume" });
    else events.push({ t: "reset" });
  }
  RANDOM.push({ name: `suite ${i}`, input: { settings: pick(ALL_SETTINGS), events } });
}

describe("magasin de l'essai de « Vous regardez encore ? » — parité", () => {
  parityCases("playback/stillWatching.trialStore.cases.json", [...SCRIPTED, ...RANDOM], play);
});
