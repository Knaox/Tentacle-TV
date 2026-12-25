/**
 * Parité du minuteur de « Vous regardez encore ? » avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/still_watching/session.rs`) : des
 * SUITES d'évènements (battements, gestes, « Continuer », « Mettre en
 * pause », réglage changé), la session après chacun — cas communs
 * `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  initialStillWatchingSession, stillWatchingActivity, stillWatchingContinue, stillWatchingNeedsPause, stillWatchingPauseNow,
  stillWatchingRemainingMs, stillWatchingTick, STILL_WATCHING_MAX_TICK_GAP_MS, STILL_WATCHING_PAUSE_GRACE_MS, type StillWatchingSession,
} from "./stillWatchingSession";
import { DEFAULT_STILL_WATCHING_SETTINGS, type StillWatchingSettings } from "./stillWatchingSettings";

type Event =
  | { t: "tick"; now: number; playing: boolean }
  | { t: "activity"; now: number }
  | { t: "continue"; now: number }
  | { t: "pauseNow"; now: number }
  | { t: "settings"; settings: StillWatchingSettings };
interface Input {
  settings: StillWatchingSettings;
  events: Event[];
}

/** La session après chaque évènement, et ce que l'encart en lit à la même heure. */
function play(input: Input) {
  let session: StillWatchingSession = initialStillWatchingSession();
  let settings = input.settings;
  let clock = 0;
  return input.events.map((event) => {
    const before = session;
    if (event.t === "settings") settings = event.settings;
    else {
      clock = event.now;
      if (event.t === "tick") session = stillWatchingTick(session, { now: event.now, playing: event.playing, settings });
      else if (event.t === "activity") session = stillWatchingActivity(session, event.now);
      else if (event.t === "continue") session = stillWatchingContinue(event.now);
      else session = stillWatchingPauseNow(session, event.now);
    }
    return {
      session,
      // Le TypeScript rend la MÊME session quand rien ne change ; le Rust, une session égale.
      changed: session !== before,
      needsPause: stillWatchingNeedsPause(session, true, clock),
      needsPauseIdle: stillWatchingNeedsPause(session, false, clock),
      remainingMs: stillWatchingRemainingMs(session, clock, settings),
      remainingAtStart: stillWatchingRemainingMs(session, 0, settings),
    };
  });
}

const SHORT: StillWatchingSettings = { enabled: true, afterMs: 10_000, countdownMs: 4_000 };
const tick = (now: number, playing = true): Event => ({ t: "tick", now, playing });
const ticks = (from: number, to: number, playing = true): Event[] => {
  const events: Event[] = [];
  for (let now = from; now <= to; now += 1_000) events.push(tick(now, playing));
  return events;
};

/** Les cas de `stillWatchingSession.test.ts`. */
const SCRIPTED: ParityInput<Input>[] = [
  { name: "demande après le temps de lecture, puis met en pause à la fin du décompte", input: { settings: SHORT, events: ticks(0, 14_000) } },
  { name: "ne compte pas une pause ni un sommeil de l'appareil", input: { settings: SHORT, events: [...ticks(0, 5_000), ...ticks(6_000, 12_000, false), tick(61_000), tick(3_661_000)] } },
  { name: "un geste remet le compteur à zéro, et répond à la question", input: { settings: SHORT, events: [...ticks(0, 8_000), { t: "activity", now: 8_500 }, ...ticks(9_000, 20_000), { t: "activity", now: 20_500 }] } },
  {
    name: "en pause, un geste ne ferme rien : seule la reprise en sort",
    input: { settings: SHORT, events: [...ticks(0, 14_000), { t: "activity", now: 15_000 }, tick(15_000), tick(14_000 + STILL_WATCHING_PAUSE_GRACE_MS - 1), tick(14_000 + STILL_WATCHING_PAUSE_GRACE_MS), { t: "continue", now: 30_000 }] },
  },
  { name: "« Mettre en pause » pendant la question", input: { settings: SHORT, events: [...ticks(0, 10_000), { t: "pauseNow", now: 11_000 }, tick(11_500), tick(11_500, false), tick(14_000, false), tick(14_000)] } },
  { name: "« Mettre en pause » hors question : rien", input: { settings: SHORT, events: [{ t: "pauseNow", now: 1 }, tick(1_000), { t: "pauseNow", now: 1_500 }] } },
  { name: "coupé, il ne demande jamais rien", input: { settings: { ...SHORT, enabled: false }, events: ticks(0, 20_000) } },
  { name: "coupé en pleine question : tout repart de zéro", input: { settings: SHORT, events: [...ticks(0, 10_000), { t: "settings", settings: { ...SHORT, enabled: false } }, tick(11_000), tick(12_000), { t: "settings", settings: SHORT }, tick(13_000)] } },
  { name: "rend la même session quand rien ne change", input: { settings: SHORT, events: [tick(1, false), { t: "activity", now: 1 }, tick(2, false)] } },
  { name: "une horloge qui recule ne compte rien", input: { settings: SHORT, events: [tick(5_000), tick(4_000), tick(4_500), tick(1_000)] } },
  { name: "le réglage du compte : une heure et demie par battements de cinq secondes", input: { settings: DEFAULT_STILL_WATCHING_SETTINGS, events: [tick(0), tick(5_000), tick(10_000), tick(5_400_000)] } },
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
const STEPS = [1_000, 1_000, 1_000, 500, 0, STILL_WATCHING_MAX_TICK_GAP_MS - 1, STILL_WATCHING_MAX_TICK_GAP_MS, STILL_WATCHING_MAX_TICK_GAP_MS + 1, STILL_WATCHING_PAUSE_GRACE_MS - 1, STILL_WATCHING_PAUSE_GRACE_MS, 60_000, -1_000, 250.5];
const SETTINGS: StillWatchingSettings[] = [SHORT, SHORT, { enabled: true, afterMs: 3_000, countdownMs: 1_000 }, { enabled: true, afterMs: 12_500.5, countdownMs: 5_000 }, { ...SHORT, enabled: false }];

const RANDOM: ParityInput<Input>[] = [];
for (let i = 0; i < 55; i++) {
  const events: Event[] = [];
  let now = Math.floor(random() * 3) * 1_000;
  const count = 8 + Math.floor(random() * 12);
  for (let j = 0; j < count; j++) {
    now += pick(STEPS);
    const roll = random();
    if (roll < 0.72) events.push(tick(now, random() < 0.85));
    else if (roll < 0.84) events.push({ t: "activity", now });
    else if (roll < 0.9) events.push({ t: "pauseNow", now });
    else if (roll < 0.95) events.push({ t: "continue", now });
    else events.push({ t: "settings", settings: pick(SETTINGS) });
  }
  RANDOM.push({ name: `suite ${i}`, input: { settings: pick(SETTINGS), events } });
}

describe("minuteur de « Vous regardez encore ? » — parité", () => {
  parityCases("playback/stillWatching.session.cases.json", [...SCRIPTED, ...RANDOM], play);
});
